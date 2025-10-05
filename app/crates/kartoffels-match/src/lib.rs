mod ctrl;
mod db;
mod id;
mod mode;
mod theme;
pub mod ui;

use self::ctrl::*;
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
use kartoffels_world::prelude::{self as w, BotId, CreateBot};
use kartoffels_worlds::World;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use sqlx::SqliteTransaction;
use std::future;
use std::pin::Pin;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::Instant;
use tokio::{select, task, time};
use tracing::{
    Instrument, Span, debug, error, info, info_span, instrument, warn,
};

pub type MatchSeed = <ChaCha8Rng as SeedableRng>::Seed;

#[derive(Clone, Debug)]
pub struct Match {
    tx: mpsc::Sender<(Span, Msg)>,
    shared: watch::Receiver<Shared>,
}

impl Match {
    const ERR: &str = "match has crashed";

    #[instrument(skip_all)]
    pub fn new(db: Database, cfg: MatchConfig) -> Self {
        info!(?cfg, "creating");

        let (tx, rx) = mpsc::channel(128);

        let world = {
            let world = w::World::new(w::Config {
                clock: cfg.clock,
                ctrl: None,
                map: w::Map::default(),
                policy: w::Policy {
                    breakpoints: false,
                    respawn: false,
                },
                seed: None,
            });

            World::new(None, world)
        };

        let (shared_tx, shared_rx) = watch::channel(Shared {
            cfg,
            world,
            next_round_at: cfg.next_round_at(),
        });

        let this = Actor::new(db, shared_tx);

        task::spawn({
            let span = info_span!(
                parent: Span::current(),
                "match",
                mode=?cfg.mode,
                theme=?cfg.theme,
            );

            async move {
                if let Err(err) = this.main(rx).await {
                    error!(?err, "match crashed");
                }
            }
            .instrument(span)
        });

        Self {
            tx,
            shared: shared_rx,
        }
    }

    pub fn id(&self) -> (MatchMode, MatchTheme) {
        (self.mode(), self.theme())
    }

    pub fn mode(&self) -> MatchMode {
        self.shared.borrow().cfg.mode
    }

    pub fn theme(&self) -> MatchTheme {
        self.shared.borrow().cfg.theme
    }

    pub fn world(&self) -> World {
        self.shared.borrow().world.clone()
    }

    pub fn next_round_at(&self) -> Instant {
        self.shared
            .borrow()
            .next_round_at
            .expect("called next_round_at() on a match with a manual clock")
    }

    #[instrument(skip_all)]
    pub async fn ping(&self) -> Result<()> {
        self.send(|tx| Msg::Ping { tx }).await?
    }

    #[instrument(skip_all)]
    pub async fn queue(
        &self,
        session: &Session,
        src: Vec<u8>,
    ) -> Result<BotId> {
        let owner = session.user_id_or_err()?;

        self.send(|tx| Msg::Queue { tx, src, owner }).await?
    }

    #[instrument(skip_all)]
    pub async fn advance(&self) -> Result<()> {
        self.send(|tx| Msg::Advance { tx }).await?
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

#[derive(Clone, Copy, Debug)]
pub struct MatchConfig {
    mode: MatchMode,
    theme: MatchTheme,
    jitter: SignedDuration,
    clock: w::Clock,
    max_playing: usize,
    max_queued: usize,
    max_winners: usize,
    auto_populate: bool,
}

impl MatchConfig {
    pub fn new(
        mode: MatchMode,
        theme: MatchTheme,
        jitter: SignedDuration,
    ) -> Self {
        Self {
            mode,
            theme,
            jitter,
            clock: w::Clock::Normal,
            max_playing: 128,
            max_queued: 256,
            max_winners: 64,
            auto_populate: true,
        }
        .checked()
    }

    fn checked(self) -> Self {
        assert!(self.max_playing <= self.max_queued);
        assert!(self.max_winners <= self.max_playing);

        self
    }

    fn next_round_at(&self) -> Option<Instant> {
        if self.clock.is_manual() {
            None
        } else {
            let now = Timestamp::now();

            let then = now
                .round(
                    TimestampRound::new()
                        .mode(RoundMode::Ceil)
                        .smallest(Unit::Minute)
                        .increment(5),
                )
                .unwrap();

            let then = then + self.jitter;

            Some(
                Instant::now()
                    .checked_add(then.duration_since(now).try_into().unwrap())
                    .unwrap(),
            )
        }
    }
}

#[derive(Debug)]
struct Shared {
    cfg: MatchConfig,
    world: World,
    next_round_at: Option<Instant>,
}

#[derive(Derivative)]
#[derivative(Debug)]
struct Actor {
    db: Database,
    id: MatchId,
    cfg: MatchConfig,
    shared: watch::Sender<Shared>,

    #[derivative(Debug = "ignore")]
    advance: Pin<Box<dyn Future<Output = ()> + Send + Sync>>,
}

impl Actor {
    fn new(db: Database, shared: watch::Sender<Shared>) -> Self {
        // HACK we don't know the match id just yet, it will be filled out
        //      during self.boot() - it's just that keeping it stored in `self`
        //      is easier than passing it around
        let id = MatchId::new(1);
        let cfg = shared.borrow().cfg;

        let advance: Pin<Box<dyn Future<Output = ()> + Send + Sync>> =
            if let Some(next_round_at) = shared.borrow().next_round_at {
                Box::pin(time::sleep_until(next_round_at))
            } else {
                Box::pin(future::pending())
            };

        Self {
            db,
            id,
            cfg,
            shared,
            advance,
        }
    }

    async fn main(mut self, mut rx: mpsc::Receiver<(Span, Msg)>) -> Result<()> {
        self.boot().await?;

        info!("ready");

        loop {
            select! {
                _ = &mut self.advance => {
                    self.advance().await.context("couldn't advance")?;
                }

                request = rx.recv() => {
                    let (span, msg) = request.context("match abandoned")?;

                    self.handle(msg).instrument(span).await;
                }
            }
        }
    }

    #[instrument(skip_all)]
    async fn boot(&mut self) -> Result<()> {
        debug!("booting");

        let mut tx = self.db.begin().await?;

        if let Some(id) =
            db::find_active_match(&mut tx, self.cfg.mode, self.cfg.theme)
                .await?
        {
            self.id = id;
            self.boot_resume(tx).await?;
        } else {
            self.boot_create(tx).await?;
        }

        Ok(())
    }

    #[instrument(skip_all)]
    async fn boot_create(
        &mut self,
        mut tx: SqliteTransaction<'_>,
    ) -> Result<()> {
        info!("creating match");

        if self.cfg.auto_populate {
            for _ in 0..self.cfg.max_playing {
                self.queue(&mut tx, prefabs::ROBERTO.src().to_vec(), None)
                    .await?;
            }
        }

        // ---

        self.id = rand::thread_rng().r#gen();
        let seed = rand::thread_rng().r#gen();

        let bots = db::create_match(
            &mut tx,
            self.id,
            self.cfg.mode,
            self.cfg.theme,
            self.cfg.max_playing,
            &seed,
        )
        .await?;

        tx.commit().await?;

        // ---

        self.sync(seed, bots).await?;

        Ok(())
    }

    #[instrument(skip_all)]
    async fn boot_resume(
        &mut self,
        mut tx: SqliteTransaction<'_>,
    ) -> Result<()> {
        info!(id=?self.id, "resuming match");

        let (seed, bots) = db::resume_match(&mut tx, self.id).await?;

        tx.commit().await?;

        self.sync(seed, bots).await?;

        Ok(())
    }

    #[instrument(skip_all)]
    async fn queue(
        &self,
        tx: &mut SqliteTransaction<'_>,
        src: Vec<u8>,
        owner: Option<UserId>,
    ) -> Result<BotId> {
        let (fw, src) = task::spawn_blocking(move || {
            Firmware::parse(&src).map(|fw| (fw, src))
        })
        .await??;

        let name = fw.name().map(|name| name.to_owned()).unwrap_or_else(|| {
            names_generator::get_random(&mut rand::thread_rng())
        });

        let id = db::create_bot(tx, &name, fw.hash(), owner).await?;

        db::queue_bot(
            tx,
            self.cfg.mode,
            self.cfg.theme,
            id,
            &src,
            db::QueueBotAt::Back,
        )
        .await?;

        Ok(id)
    }

    #[instrument(skip_all)]
    async fn requeue(
        &self,
        tx: &mut SqliteTransaction<'_>,
        id: BotId,
        src: &[u8],
    ) -> Result<()> {
        db::queue_bot(
            tx,
            self.cfg.mode,
            self.cfg.theme,
            id,
            src,
            db::QueueBotAt::Front,
        )
        .await?;

        Ok(())
    }

    #[instrument(skip_all)]
    async fn advance(&mut self) -> Result<()> {
        let mut tx = self.db.begin().await?;

        // ---

        let winners =
            db::finish_match(&mut tx, self.id, self.cfg.max_winners).await?;

        for (idx, db::PlayingBot { id, src }) in
            winners.iter().rev().enumerate()
        {
            debug!(?id, "requeueing bot {}/{}", idx + 1, winners.len());

            if let Err(err) = self.requeue(&mut tx, *id, src).await {
                warn!(
                    ?id,
                    ?err,
                    "couldn't requeue winner, continuing without it"
                );
            }
        }

        // ---

        let id: MatchId = rand::thread_rng().r#gen();
        let seed: MatchSeed = rand::thread_rng().r#gen();

        let bots = db::create_match(
            &mut tx,
            id,
            self.cfg.mode,
            self.cfg.theme,
            self.cfg.max_playing,
            &seed,
        )
        .await?;

        tx.commit().await?;

        self.sync(seed, bots).await?;

        // ---

        if let Some(next_round_at) = self.cfg.next_round_at() {
            self.shared.send_modify(|shared| {
                shared.next_round_at = Some(next_round_at);
            });

            self.advance = Box::pin(time::sleep_until(next_round_at));
        } else {
            self.advance = Box::pin(future::pending());
        }

        self.id = id;

        info!(?id, "next round started");

        Ok(())
    }

    #[instrument(skip_all)]
    async fn sync(
        &self,
        seed: MatchSeed,
        bots: Vec<db::PlayingBot>,
    ) -> Result<()> {
        debug!("syncing world");

        let mut rng = ChaCha8Rng::from_seed(seed);
        let world = self.shared.borrow().world.clone();

        world
            .set_ctrl(WorldCtrl::new(self.db.clone(), self.id))
            .await
            .context("couldn't update world's controller")?;

        self.cfg
            .theme
            .init(&mut rng, &world)
            .await
            .context("couldn't initialize the world")?;

        let bots_len = bots.len();

        for (idx, db::PlayingBot { id, src }) in bots.into_iter().enumerate() {
            debug!(?id, "spawning bot {}/{}", idx + 1, bots_len);

            let src = task::spawn_blocking(move || {
                Firmware::parse(&src).context("couldn't parse firmware")
            })
            .await
            .context("couldn't parse firmware")
            .flatten();

            let src = match src {
                Ok(src) => src,

                Err(err) => {
                    warn!(
                        ?id,
                        ?err,
                        "couldn't spawn bot, continuing without it"
                    );

                    continue;
                }
            };

            world.create_bot(CreateBot::new(src).with_id(id)).await?;
        }

        Ok(())
    }

    async fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Ping { tx } => {
                _ = tx.send(self.handle_ping().await);
            }
            Msg::Queue { tx, src, owner } => {
                _ = tx.send(self.handle_queue(src, owner).await);
            }
            Msg::Advance { tx } => {
                _ = tx.send(self.advance().await);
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

    async fn handle_queue(
        &mut self,
        src: Vec<u8>,
        owner: UserId,
    ) -> Result<BotId> {
        let mut tx = self.db.begin().await?;

        if db::count_queued_bots(&mut tx, self.cfg.mode, self.cfg.theme).await?
            >= self.cfg.max_queued
        {
            return Err(anyhow!(
                "too many bots are already queued, try again later"
            ));
        }

        let id = self.queue(&mut tx, src, Some(owner)).await?;

        tx.commit().await?;

        Ok(id)
    }
}

#[derive(Derivative)]
#[derivative(Debug)]
enum Msg {
    Ping {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Result<()>>,
    },

    Queue {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Result<BotId>>,
        owner: UserId,
        src: Vec<u8>,
    },

    Advance {
        #[derivative(Debug = "ignore")]
        tx: oneshot::Sender<Result<()>>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use kartoffels_auth::{Auth, UserPublicKey};
    use kartoffels_prefabs::{DUMMY, ROBERTO};

    fn config() -> MatchConfig {
        MatchConfig {
            mode: MatchMode::Deathmatch,
            theme: MatchTheme::Arena,
            jitter: SignedDuration::ZERO,
            clock: w::Clock::manual(),
            max_playing: 16,
            max_queued: 32,
            max_winners: 8,
            auto_populate: true,
        }
    }

    async fn system(config: MatchConfig) -> (Database, Auth, Match) {
        let db = Database::test().await;
        let auth = Auth::new(db.clone());
        let target = Match::new(db.clone(), config.checked());

        (db, auth, target)
    }

    #[tokio::test]
    async fn smoke() {
        let (_, auth, target) = system(config()).await;

        // ---

        target.ping().await.unwrap();

        assert_eq!(
            config().max_playing,
            target.world().snapshot().bots.len(),
            "make sure auto-populate works",
        );

        // ---

        let session =
            auth.sign_in(Some(&UserPublicKey::first())).await.unwrap();

        let id = target.queue(&session, DUMMY.src().to_vec()).await.unwrap();

        target.ping().await.unwrap();

        // Make sure that bot doesn't get spawned immediately upon being queued
        assert!(
            target
                .world()
                .snapshot()
                .bots
                .iter()
                .all(|bot| bot.id != id),
        );

        target.advance().await.unwrap();
        target.ping().await.unwrap();

        // ... but rather during the next round
        assert!(
            target
                .world()
                .snapshot()
                .bots
                .iter()
                .any(|bot| bot.id == id),
        );
    }

    #[tokio::test]
    async fn anonymous() {
        let (_, auth, target) = system(config()).await;
        let session = auth.sign_in(None).await.unwrap();

        let actual = target
            .queue(&session, Vec::new())
            .await
            .unwrap_err()
            .to_string();

        assert_eq!("you must be signed in to perform this action", actual);

        target.ping().await.unwrap();
    }

    #[tokio::test]
    async fn overcrowded() {
        let (_, auth, target) = system(MatchConfig {
            auto_populate: false,
            ..config()
        })
        .await;

        // ---

        target.ping().await.unwrap();

        assert_eq!(
            0,
            target.world().snapshots().next().await.unwrap().bots.len(),
        );

        // ---

        let session =
            auth.sign_in(Some(&UserPublicKey::first())).await.unwrap();

        for _ in 0..config().max_queued {
            target
                .queue(&session, ROBERTO.src().to_vec())
                .await
                .unwrap();
        }

        let actual = target
            .queue(&session, Vec::new())
            .await
            .unwrap_err()
            .to_string();

        assert_eq!("too many bots are already queued, try again later", actual);
    }
}
