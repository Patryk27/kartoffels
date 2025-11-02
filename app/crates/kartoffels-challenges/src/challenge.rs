mod db;

use anyhow::{Context, Result};
use futures::future::BoxFuture;
use kartoffels_auth::{UserId, UserName};
use kartoffels_cpu::Firmware;
use kartoffels_database::Database;
use kartoffels_ui::MsgLine;
use kartoffels_world::prelude::{BotHash, BotId, BotName, Ticks};
use kartoffels_world_ui::ViewCtrl;
use kartoffels_worlds::World;
use sqlx::prelude::FromRow;
use std::ops::Deref;
use std::sync::LazyLock;
use termwiz::input::KeyCode;
use tracing::{debug, info, instrument};

#[derive(Debug)]
pub struct Challenge {
    db: Database,
    def: &'static ChallengeDef,
}

impl Challenge {
    const MAX_RANKED_SCORES: i64 = 1024;

    #[instrument(skip_all)]
    pub async fn new(db: Database, def: &'static ChallengeDef) -> Result<Self> {
        let mut tx = db.begin().await?;

        db::init(&mut tx, def.id)
            .await
            .context("couldn't initialize database")?;

        tx.commit().await?;

        Ok(Self { db, def })
    }

    #[instrument(skip(self))]
    pub async fn add_score(
        &self,
        user_id: UserId,
        bot_name: &BotName,
        bot_hash: &BotHash,
        time: Ticks,
        size: usize,
    ) -> Result<()> {
        info!("adding score");

        let mut tx = self.db.begin().await?;
        let time = time.as_ticks() as i64;
        let size = size as i64;

        let bot_id = db::create_bot(&mut tx, user_id, bot_name, bot_hash)
            .await
            .context("couldn't create bot")?;

        db::create_score(&mut tx, self.def.id, bot_id, user_id, time, size)
            .await
            .context("couldn't create score")?;

        for (metric, value) in [("time", time), ("size", size)] {
            db::refresh_score_ranks(&mut tx, self.def.id, metric, value)
                .await
                .context("couldn't refresh score ranks")?;
        }

        tx.commit().await?;

        Ok(())
    }

    #[instrument(skip(self))]
    pub async fn scores(
        &self,
        query: ChallengeScoreQuery,
    ) -> Result<ChallengeScores> {
        debug!("fetching scores");

        let mut tx = self.db.begin().await?;

        let by_time = db::scores(&mut tx, self.def.id, query, "time")
            .await
            .context("couldn't get time-scores")?;

        let by_size = db::scores(&mut tx, self.def.id, query, "size")
            .await
            .context("couldn't get size-scores")?;

        Ok(ChallengeScores { by_time, by_size })
    }
}

impl Deref for Challenge {
    type Target = ChallengeDef;

    fn deref(&self) -> &Self::Target {
        self.def
    }
}

#[derive(Debug)]
pub struct ChallengeDef {
    pub id: &'static str,
    pub lead: &'static str,
    pub desc: &'static LazyLock<Vec<MsgLine>>,
    pub key: KeyCode,
    pub play: ChallengePlay,
    pub eval: ChallengeEval,
}

pub type ChallengePlay =
    for<'a> fn(&'a World, &'a ViewCtrl) -> BoxFuture<'a, Result<()>>;

pub type ChallengeEval =
    for<'a> fn(&'a World, &'a Firmware) -> BoxFuture<'a, Result<Ticks>>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChallengeScoreQuery {
    Best,
    BestOf(UserId),
    BestIncluding(UserId, BotId),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChallengeScores {
    pub by_time: Vec<ChallengeScore>,
    pub by_size: Vec<ChallengeScore>,
}

#[derive(Clone, Debug, PartialEq, FromRow)]
pub struct ChallengeScore {
    pub rank: u32,
    pub bot: BotName,
    pub user: UserName,
    pub score: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use kartoffels_auth::{Auth, Session};
    use pretty_assertions as pa;
    use rand::Rng;
    use std::path::Path;
    use std::time::{Duration, Instant};

    static DEF: ChallengeDef = ChallengeDef {
        id: "test",
        lead: "",
        desc: &DESC,
        key: KeyCode::Char('t'),
        play: |_, _| todo!(),
        eval: |_, _| todo!(),
    };

    static DESC: LazyLock<Vec<MsgLine>> = LazyLock::new(|| todo!());

    #[tokio::test]
    async fn smoke() {
        let db = Database::test().await;
        let auth = Auth::new(db.clone());
        let target = Challenge::new(db, &DEF).await.unwrap();

        let joe = auth.sign_in_random().await;
        let ana = auth.sign_in_random().await;
        let sam = auth.sign_in_random().await;

        // ---

        let scores = {
            let joe = joe.user_id().unwrap();
            let ana = ana.user_id().unwrap();
            let sam = sam.user_id().unwrap();

            [
                // (user, bot, time, size)
                (joe, "a", 10_000_000, 19 * 1024),
                (ana, "b", 11_000_000, 18 * 1024),
                (joe, "c", 12_000_000, 17 * 1024),
                (ana, "d", 13_000_000, 16 * 1024),
                (joe, "e", 14_000_000, 15 * 1024),
                (ana, "f", 15_000_000, 14 * 1024),
                (joe, "g", 16_000_000, 13 * 1024),
                (ana, "h", 17_000_000, 12 * 1024),
                (joe, "i", 18_000_000, 11 * 1024),
                (ana, "j", 19_000_000, 10 * 1024),
                (sam, "x", 20_000_000, 20 * 1024),
                (sam, "y", 21_000_000, 21 * 1024),
                (sam, "z", 22_000_000, 22 * 1024),
            ]
        };

        for (user, bot, time, size) in scores {
            target
                .add_score(
                    user,
                    &BotName::new(bot),
                    &BotHash::empty(),
                    Ticks::new(time),
                    size,
                )
                .await
                .unwrap();
        }

        let score = |rank, bot: &str, user: &Session, score| ChallengeScore {
            rank,
            bot: BotName::new(bot),
            user: user.user_name().unwrap().clone(),
            score,
        };

        // ---

        let expected = ChallengeScores {
            by_time: vec![
                score(1, "a", &joe, 10_000_000),
                score(2, "b", &ana, 11_000_000),
                score(3, "c", &joe, 12_000_000),
                score(4, "d", &ana, 13_000_000),
                score(5, "e", &joe, 14_000_000),
            ],
            by_size: vec![
                score(1, "j", &ana, 10 * 1024),
                score(2, "i", &joe, 11 * 1024),
                score(3, "h", &ana, 12 * 1024),
                score(4, "g", &joe, 13 * 1024),
                score(5, "f", &ana, 14 * 1024),
            ],
        };

        let actual = target.scores(ChallengeScoreQuery::Best).await.unwrap();

        pa::assert_eq!(expected, actual);

        // ---

        let actual = target
            .scores(ChallengeScoreQuery::BestOf(sam.user_id().unwrap()))
            .await
            .unwrap();

        // panic!("{actual:#?}");
    }

    #[ignore]
    #[tokio::test]
    async fn bench() {
        let db = Database::new(Some(Path::new("/tmp/test.db")))
            .await
            .unwrap();

        let auth = Auth::new(db.clone());
        let target = Challenge::new(db, &DEF).await.unwrap();
        let mut rng = rand::thread_rng();

        for user_idx in 0..1024 {
            println!("> {user_idx}/1024");

            let user = auth.sign_in_random().await;
            let user_id = user.user_id().unwrap();
            let mut tt = Duration::default();

            for bot_idx in 0..128 {
                let bot_name = BotName::new(format!("bot-{bot_idx}"));
                let bot_hash = BotHash::empty();
                let ticks = Ticks::new(rng.gen_range(1_000_000..100_000_000));
                let size = rng.gen_range(1024..128 * 1024);
                let tt2 = Instant::now();

                target
                    .add_score(user_id, &bot_name, &bot_hash, ticks, size)
                    .await
                    .unwrap();

                tt += tt2.elapsed();
            }

            println!("  avg {:?} per call", tt / 128);
        }
    }
}
