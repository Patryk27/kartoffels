mod db;
mod id;
mod mode;
mod theme;
pub mod ui;

pub use self::id::*;
pub use self::mode::*;
pub use self::theme::*;
use anyhow::{Context, Result, anyhow};
use derivative::Derivative;
use jiff::{RoundMode, SignedDuration, Timestamp, TimestampRound, Unit};
use kartoffels_auth::{Session, UserId};
use kartoffels_cpu::Firmware;
use kartoffels_database::Database;
use kartoffels_prefabs as prefabs;
use kartoffels_world::prelude::{self as w, BotId, CreateBotRequest};
use kartoffels_worlds::World;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use sqlx::SqliteTransaction;
use std::pin::Pin;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{Instant, Sleep};
use tokio::{select, task, time};
use tracing::{Instrument, Span, debug, error, info, instrument, warn};

pub type MatchSeed = <ChaCha8Rng as SeedableRng>::Seed;

#[derive(Clone, Debug)]
pub struct Match {
    tx: mpsc::Sender<(Span, Msg)>,
    shared: watch::Receiver<Shared>,
}

impl Match {
    const ERR: &str = "match has crashed";

    #[instrument(name = "match", skip(db, jitter))]
    pub fn new(
        db: Database,
        mode: MatchMode,
        theme: MatchTheme,
        jitter: SignedDuration,
    ) -> Self {
        info!(?jitter, "creating");

        let (tx, rx) = mpsc::channel(128);

        let world = {
            let world = kartoffels_world::create(w::Config {
                clock: w::Clock::Normal,
                events: false,
                map: w::Map::default(),
                policy: w::Policy {
                    allow_breakpoints: false,
                    auto_respawn: false,
                    max_alive_bots: 128,
                    max_queued_bots: 128,
                },
                seed: None,
            });

            World::new(None, world)
        };

        let (shared_tx, shared_rx) = watch::channel(Shared {
            mode,
            theme,
            world,
            next_round_at: Actor::next_round_at(jitter),
        });

        let this = Actor::new(db, jitter, shared_tx);

        task::spawn(
            async move {
                if let Err(err) = this.main(rx).await {
                    error!(?mode, ?theme, ?err, "match crashed");
                }
            }
            .in_current_span(),
        );

        Self {
            tx,
            shared: shared_rx,
        }
    }

    pub fn id(&self) -> (MatchMode, MatchTheme) {
        self.shared.borrow().id()
    }

    pub fn mode(&self) -> MatchMode {
        self.shared.borrow().mode
    }

    pub fn theme(&self) -> MatchTheme {
        self.shared.borrow().theme
    }

    pub fn world(&self) -> World {
        self.shared.borrow().world.clone()
    }

    pub fn next_round_at(&self) -> Instant {
        self.shared.borrow().next_round_at
    }

    #[instrument(skip_all)]
    pub async fn ping(&self) -> Result<()> {
        self.send(|tx| Msg::Ping { tx }).await?
    }

    #[instrument(skip_all)]
    pub async fn submit(
        &self,
        session: &Session,
        src: Vec<u8>,
    ) -> Result<BotId> {
        let owner = session.user_id_or_err()?;

        self.send(|tx| Msg::Submit { tx, owner, src }).await?
    }

    async fn send<T>(
        &self,
        req: impl FnOnce(oneshot::Sender<T>) -> Msg,
    ) -> Result<T> {
        let (tx, rx) = oneshot::channel();

        self.send_ex(req(tx)).await?;

        rx.await.context(Self::ERR)
    }

    async fn send_ex(&self, req: Msg) -> Result<()> {
        self.tx
            .send((Span::current(), req))
            .await
            .map_err(|_| anyhow!("{}", Self::ERR))?;

        Ok(())
    }
}

#[derive(Debug)]
struct Shared {
    mode: MatchMode,
    theme: MatchTheme,
    world: World,
    next_round_at: Instant,
}

impl Shared {
    fn id(&self) -> (MatchMode, MatchTheme) {
        (self.mode, self.theme)
    }
}

#[derive(Debug)]
struct Actor {
    db: Database,
    jitter: SignedDuration,
    shared: watch::Sender<Shared>,
    advance: Pin<Box<Sleep>>,
}

impl Actor {
    const MAX_QUEUE_LEN: u32 = 256;

    fn new(
        db: Database,
        jitter: SignedDuration,
        shared: watch::Sender<Shared>,
    ) -> Self {
        let advance = time::sleep_until(shared.borrow().next_round_at);

        Self {
            db,
            jitter,
            shared,
            advance: Box::pin(advance),
        }
    }

    async fn main(mut self, mut rx: mpsc::Receiver<(Span, Msg)>) -> Result<()> {
        let mut id = self.boot().await?;

        info!("ready");

        loop {
            select! {
                _ = &mut self.advance => {
                    id = self.advance(id).await.context("couldn't advance")?;
                }

                request = rx.recv() => {
                    let (span, msg) = request.context("match abandoned")?;

                    self.handle(msg).instrument(span).await;
                }
            }
        }
    }

    async fn boot(&mut self) -> Result<MatchId> {
        debug!("booting");

        let mut tx = self.db.begin().await?;
        let (mode, theme) = self.shared.borrow().id();

        if let Some((id, _seed)) =
            db::find_active_match(&mut tx, mode, theme).await?
        {
            self.boot_resume(id).await
        } else {
            self.boot_create().await
        }
    }

    #[instrument(skip_all)]
    async fn boot_create(&mut self) -> Result<MatchId> {
        info!("creating match");

        let mut tx = self.db.begin().await?;
        let (mode, theme) = self.shared.borrow().id();

        if db::count_queued_bots(&mut tx, mode, theme).await? == 0 {
            for _ in 0..128 {
                Self::submit(
                    &mut tx,
                    mode,
                    theme,
                    None,
                    prefabs::ROBERTO.src().to_vec(),
                )
                .await?;
            }
        } else {
            warn!(
                "it seems this match has been already partially created, \
                 trying to recover"
            );
        }

        // ---

        let id: MatchId = rand::thread_rng().r#gen();
        let seed: MatchSeed = rand::thread_rng().r#gen();
        let bots = db::start_match(&mut tx, id, mode, theme, &seed).await?;

        tx.commit().await?;

        // ---

        self.sync(seed, bots).await?;

        Ok(id)
    }

    #[instrument(skip_all)]
    async fn boot_resume(&mut self, id: MatchId) -> Result<MatchId> {
        info!(?id, "resuming match");

        let mut tx = self.db.begin().await?;
        let (seed, bots) = db::resume_match(&mut tx, id).await?;

        tx.commit().await?;

        self.sync(seed, bots).await?;

        Ok(id)
    }

    #[instrument(skip_all)]
    async fn submit(
        tx: &mut SqliteTransaction<'_>,
        mode: MatchMode,
        theme: MatchTheme,
        owner: Option<UserId>,
        src: Vec<u8>,
    ) -> Result<BotId> {
        let id: BotId = rand::thread_rng().r#gen();

        let (fw, src) = task::spawn_blocking(move || {
            Firmware::parse(&src).map(|fw| (fw, src))
        })
        .await??;

        let name = fw.name().map(|name| name.to_owned()).unwrap_or_else(|| {
            names_generator::get_random(&mut rand::thread_rng())
        });

        db::queue_bot(tx, mode, theme, id, &name, fw.hash(), owner, &src)
            .await?;

        Ok(id)
    }

    #[instrument(skip_all)]
    async fn advance(&mut self, id: MatchId) -> Result<MatchId> {
        let mut tx = self.db.begin().await?;
        let (mode, theme) = self.shared.borrow().id();

        // TODO
        let _carried_bots = {
            info!(?id, "finishing current round");

            db::finish_match(&mut tx, id).await?
        };

        // ---

        let id: MatchId = rand::thread_rng().r#gen();
        let seed: MatchSeed = rand::thread_rng().r#gen();

        info!(?id, "starting next round");

        let bots = db::start_match(&mut tx, id, mode, theme, &seed).await?;

        tx.commit().await?;

        self.sync(seed, bots).await?;

        // ---

        let next_round_at = Self::next_round_at(self.jitter);

        self.shared.send_modify(|shared| {
            shared.next_round_at = next_round_at;
        });

        self.advance = Box::pin(time::sleep_until(next_round_at));

        info!(?id, "next round started");

        Ok(id)
    }

    async fn sync(&self, seed: MatchSeed, bots: Vec<db::Bot>) -> Result<()> {
        let mut rng = ChaCha8Rng::from_seed(seed);
        let world = self.shared.borrow().world.clone();
        let theme = self.shared.borrow().theme;

        theme
            .init(&mut rng, &world)
            .await
            .context("couldn't initialize the world")?;

        let bots_len = bots.len();

        for (idx, db::Bot { id, src }) in bots.into_iter().enumerate() {
            debug!(?id, "creating bot {}/{}", idx + 1, bots_len);

            let src = task::spawn_blocking(move || {
                Firmware::parse(&src).context("couldn't parse firmware")
            })
            .await
            .context("couldn't parse firmware")
            .flatten();

            let src = match src {
                Ok(src) => src,

                Err(err) => {
                    warn!(?id, ?err, "couldn't create bot, continuing");
                    continue;
                }
            };

            // TODO this generates a new bot id
            world.create_bot(CreateBotRequest::new(src)).await?;
        }

        Ok(())
    }

    async fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Ping { tx } => {
                _ = tx.send(self.handle_ping().await);
            }

            Msg::Submit { tx, owner, src } => {
                _ = tx.send(self.handle_submit(owner, src).await);
            }
        }
    }

    async fn handle_ping(&self) -> Result<()> {
        { self.shared.borrow().world.clone() }
            .ping()
            .await
            .context("couldn't ping world")?;

        Ok(())
    }

    async fn handle_submit(
        &mut self,
        owner: UserId,
        src: Vec<u8>,
    ) -> Result<BotId> {
        let mut tx = self.db.begin().await?;
        let (mode, theme) = self.shared.borrow().id();

        if db::count_queued_bots(&mut tx, mode, theme).await?
            >= Self::MAX_QUEUE_LEN
        {
            return Err(anyhow!(
                "too many bots are already queued, try again later"
            ));
        }

        let id = Self::submit(&mut tx, mode, theme, Some(owner), src).await?;

        tx.commit().await?;

        Ok(id)
    }

    fn next_round_at(jitter: SignedDuration) -> Instant {
        let now = Timestamp::now();

        let then = now
            .round(
                TimestampRound::new()
                    .mode(RoundMode::Ceil)
                    .smallest(Unit::Minute)
                    .increment(5),
            )
            .unwrap();

        let then = then + jitter;

        Instant::now()
            .checked_add(then.duration_since(now).try_into().unwrap())
            .unwrap()
    }
}

#[derive(Derivative)]
#[derivative(Debug)]
enum Msg {
    Ping {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Result<()>>,
    },

    Submit {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Result<BotId>>,
        owner: UserId,
        src: Vec<u8>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use kartoffels_auth::{Auth, UserPublicKey};
    use kartoffels_prefabs::ROBERTO;

    async fn system() -> (Database, Auth, Match) {
        let db = Database::test().await;
        let auth = Auth::new(db.clone());

        let target = Match::new(
            db.clone(),
            MatchMode::Deathmatch,
            MatchTheme::Arena,
            SignedDuration::ZERO,
        );

        (db, auth, target)
    }

    #[tokio::test]
    async fn smoke() {
        let (_, auth, target) = system().await;

        let session =
            auth.sign_in(Some(&UserPublicKey::first())).await.unwrap();

        target
            .submit(&session, ROBERTO.src().to_vec())
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn anonymous() {
        let (_, auth, target) = system().await;
        let session = auth.sign_in(None).await.unwrap();

        let actual = target
            .submit(&session, Vec::new())
            .await
            .unwrap_err()
            .to_string();

        assert_eq!("you must be signed in to perform this action", actual);
    }
}
