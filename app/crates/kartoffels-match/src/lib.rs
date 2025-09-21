mod mode;
mod theme;

pub use self::mode::*;
pub use self::theme::*;
use anyhow::{Context, Result, anyhow};
use chrono::Utc;
use derivative::Derivative;
use kartoffels_auth::{Session, UserId};
use kartoffels_cpu::Firmware;
use kartoffels_database::Database;
use kartoffels_world::prelude::{self as w, BotId};
use rand::Rng;
use sqlx::Row;
use sqlx::sqlite::SqliteRow;
use tokio::sync::{mpsc, oneshot};
use tokio::{select, task};
use tracing::{Instrument, Span, error, info, instrument};

#[derive(Clone, Debug)]
pub struct Match {
    tx: mpsc::Sender<(Span, Request)>,
    mode: MatchMode,
    theme: MatchTheme,
    world: w::World,
}

impl Match {
    const ERR: &str = "match has crashed";

    #[instrument(skip(db))]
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

        let this = Actor {
            db,
            mode,
            theme,
            world: world.clone(),
        };

        task::spawn(async move {
            if let Err(err) = this.main(rx).await {
                error!(?mode, ?theme, ?err, "match crashed");
            }
        });

        Self {
            tx,
            mode,
            theme,
            world,
        }
    }

    pub fn mode(&self) -> MatchMode {
        self.mode
    }

    pub fn theme(&self) -> MatchTheme {
        self.theme
    }

    pub async fn submit(
        &self,
        session: &Session,
        src: Vec<u8>,
    ) -> Result<BotId> {
        let owner = session.user_id_or_err()?;

        self.send(|tx| Request::Submit { tx, owner, src }).await?
    }

    async fn send<T>(
        &self,
        req: impl FnOnce(oneshot::Sender<T>) -> Request,
    ) -> Result<T> {
        let (tx, rx) = oneshot::channel();

        self.send_ex(req(tx)).await?;

        rx.await.context(Self::ERR)
    }

    async fn send_ex(&self, req: Request) -> Result<()> {
        self.tx
            .send((Span::current(), req))
            .await
            .map_err(|_| anyhow!("{}", Self::ERR))?;

        Ok(())
    }
}

#[derive(Debug)]
struct Actor {
    db: Database,
    mode: MatchMode,
    theme: MatchTheme,
    world: w::World,
}

impl Actor {
    const MAX_QUEUE_LEN: u32 = 256;

    #[instrument(skip(self, rx))]
    async fn main(
        mut self,
        mut rx: mpsc::Receiver<(Span, Request)>,
    ) -> Result<()> {
        loop {
            select! {
                request = rx.recv() => {
                    let (span, request) = request.context("match abandoned")?;

                    self.handle(request).instrument(span).await;
                }
            }
        }
    }

    async fn handle(&mut self, request: Request) {
        match request {
            Request::Submit { tx, owner, src } => {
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

        let queue_len: u32 = sqlx::query(
            "select count(*) \
                   from match_queue \
                  where match_mode = ? and \
                        match_theme = ?",
        )
        .bind(self.mode)
        .bind(self.theme)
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
        .bind(Utc::now())
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            "insert into match_queue \
             (match_mode, match_theme, bot_id, bot_src, uploaded_at) values \
             (?, ?, ?, ?, ?)",
        )
        .bind(self.mode)
        .bind(self.theme)
        .bind(id)
        .bind(src)
        .bind(Utc::now())
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(id)
    }
}

#[derive(Derivative)]
#[derivative(Debug)]
enum Request {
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
