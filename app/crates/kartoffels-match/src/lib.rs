mod mode;
mod theme;
mod ui;

pub use self::mode::*;
pub use self::theme::*;
pub use self::ui::*;
use anyhow::{Context, Result, anyhow};
use derivative::Derivative;
use jiff::{RoundMode, Timestamp, TimestampRound, Unit};
use jiff_sqlx::ToSqlx;
use kartoffels_auth::{Session, UserId};
use kartoffels_cpu::Firmware;
use kartoffels_database::Database;
use kartoffels_world::prelude::{self as w, BotId};
use rand::Rng;
use sqlx::Row;
use sqlx::sqlite::SqliteRow;
use std::pin::Pin;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{Instant, Sleep};
use tokio::{select, task, time};
use tracing::{Instrument, Span, error, info, instrument};

#[derive(Clone, Debug)]
pub struct Match {
    tx: mpsc::Sender<(Span, Msg)>,
    state: watch::Receiver<State>,
}

impl Match {
    const ERR: &str = "match has crashed";

    #[instrument(name = "match", skip(db))]
    pub fn new(db: Database, mode: MatchMode, theme: MatchTheme) -> Self {
        info!("creating");

        let (tx, rx) = mpsc::channel(128);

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

        let (state_tx, state_rx) = watch::channel(State {
            mode,
            theme,
            world,
            next_round_at: Actor::next_round_at(),
        });

        let this = Actor {
            db,
            state: state_tx,
            next_round: Box::pin(time::sleep_until(Instant::now())),
        };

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
            state: state_rx,
        }
    }

    pub fn id(&self) -> (MatchMode, MatchTheme) {
        (self.mode(), self.theme())
    }

    pub fn mode(&self) -> MatchMode {
        self.state.borrow().mode
    }

    pub fn theme(&self) -> MatchTheme {
        self.state.borrow().theme
    }

    pub fn world(&self) -> w::World {
        self.state.borrow().world.clone()
    }

    pub fn next_round_at(&self) -> Instant {
        self.state.borrow().next_round_at
    }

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
struct State {
    mode: MatchMode,
    theme: MatchTheme,
    world: w::World,
    next_round_at: Instant,
}

#[derive(Debug)]
struct Actor {
    db: Database,
    state: watch::Sender<State>,
    next_round: Pin<Box<Sleep>>,
}

impl Actor {
    const MAX_QUEUE_LEN: u32 = 256;

    async fn main(mut self, mut rx: mpsc::Receiver<(Span, Msg)>) -> Result<()> {
        enum Event {
            Request((Span, Msg)),
            StartNextRound,
        }

        loop {
            let event = select! {
                request = rx.recv() => {
                    Event::Request(request.context("match abandoned")?)
                }
                _ = &mut self.next_round => {
                    Event::StartNextRound
                }
            };

            match event {
                Event::Request((span, msg)) => {
                    self.handle(msg).instrument(span).await;
                }
                Event::StartNextRound => {
                    self.next_round().await;
                }
            }
        }
    }

    async fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Submit { tx, owner, src } => {
                _ = tx.send(self.handle_submit(owner, src).await);
            }
        }
    }

    async fn handle_submit(
        &mut self,
        owner: UserId,
        src: Vec<u8>,
    ) -> Result<BotId> {
        let mut tx = self.db.begin().await?;
        let mode = self.state.borrow().mode;
        let theme = self.state.borrow().theme;

        let queue_len: u32 = sqlx::query(
            "select count(*) \
               from match_queue \
              where match_mode = ? and \
                    match_theme = ?",
        )
        .bind(mode)
        .bind(theme)
        .map(|row: SqliteRow| row.get(0))
        .fetch_optional(&mut *tx)
        .await?
        .unwrap_or(0);

        if queue_len >= Self::MAX_QUEUE_LEN {
            return Err(anyhow!(
                "too many bots are already queued, try again later"
            ));
        }

        let id: BotId = rand::thread_rng().r#gen();

        let (fw, src) = task::spawn_blocking(move || {
            Firmware::parse(&src).map(|fw| (fw, src))
        })
        .await??;

        let name = fw
            .name()
            .map(|name| name.to_owned())
            .unwrap_or_else(|| String::from("todo-randomize"));

        let hash = fw.hash();

        sqlx::query(
            "insert into bot
             (id, name, hash, owner, created_at) values \
             (?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(name)
        .bind(hash)
        .bind(owner)
        .bind(Timestamp::now().to_sqlx())
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            "insert into match_queue \
             (match_mode, match_theme, bot_id, bot_src, uploaded_at) values \
             (?, ?, ?, ?, ?)",
        )
        .bind(mode)
        .bind(theme)
        .bind(id)
        .bind(src)
        .bind(Timestamp::now().to_sqlx())
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(id)
    }

    async fn next_round(&mut self) {
        info!("next round");

        let next_round_at = Self::next_round_at();

        self.state.send_modify(|state| {
            state.next_round_at = next_round_at;
        });

        self.next_round = Box::pin(time::sleep_until(next_round_at));
    }

    fn next_round_at() -> Instant {
        let now = Timestamp::now();

        let then = now
            .round(
                TimestampRound::new()
                    .mode(RoundMode::Ceil)
                    .smallest(Unit::Minute)
                    .increment(5),
            )
            .unwrap();

        Instant::now()
            .checked_add(then.duration_since(now).try_into().unwrap())
            .unwrap()
    }
}

#[derive(Derivative)]
#[derivative(Debug)]
enum Msg {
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

        let target =
            Match::new(db.clone(), MatchMode::Deathmatch, MatchTheme::Arena);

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
