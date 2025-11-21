mod db;

use anyhow::{Context, Result};
use futures::future::BoxFuture;
use kartoffels_auth::{UserId, UserName};
use kartoffels_cpu::Firmware;
use kartoffels_db::Database;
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

    #[allow(dead_code)] // TODO
    max_ranked_scores: i64,
}

impl Challenge {
    #[instrument(skip_all)]
    pub async fn new(db: Database, def: &'static ChallengeDef) -> Result<Self> {
        Self::new_ex(db, def, 1024).await
    }

    #[instrument(skip_all)]
    async fn new_ex(
        db: Database,
        def: &'static ChallengeDef,
        max_ranked_scores: i64,
    ) -> Result<Self> {
        // TODO
        // db::init(&mut tx, def.id)
        //     .await
        //     .context("couldn't initialize database")?;

        Ok(Self {
            db,
            def,
            max_ranked_scores,
        })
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
            db::refresh_score_ranks(
                &mut tx,
                self.def.id,
                self.max_ranked_scores,
                metric,
                value,
            )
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
    Best {
        count: usize,
    },
    BestOf {
        user_id: UserId,
        count: usize,
    },

    #[allow(dead_code)] // TODO
    BestIncluding {
        user_id: UserId,
        bot_id: BotId,
        count: usize,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChallengeScores {
    pub by_time: Vec<ChallengeScore>,
    pub by_size: Vec<ChallengeScore>,
}

#[derive(Clone, Debug, PartialEq, FromRow)]
pub struct ChallengeScore {
    pub nth: u32,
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

        let score = |nth, bot: &str, user: &Session, score| ChallengeScore {
            nth,
            bot: BotName::new(bot),
            user: user.user_name().unwrap().clone(),
            score,
        };

        // ---

        let actual = target
            .scores(ChallengeScoreQuery::Best { count: 5 })
            .await
            .unwrap();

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

        pa::assert_eq!(expected, actual);

        // ---

        let actual = target
            .scores(ChallengeScoreQuery::BestOf {
                user_id: sam.user_id().unwrap(),
                count: 5,
            })
            .await
            .unwrap();

        let expected = ChallengeScores {
            by_time: vec![
                score(11, "x", &sam, 20_000_000),
                score(12, "y", &sam, 21_000_000),
                score(13, "z", &sam, 22_000_000),
            ],
            by_size: vec![
                score(11, "x", &sam, 20 * 1024),
                score(12, "y", &sam, 21 * 1024),
                score(13, "z", &sam, 22 * 1024),
            ],
        };

        pa::assert_eq!(expected, actual);
    }

    #[tokio::test]
    async fn stress() {
        let db = Database::new(None).await.unwrap();
        let auth = Auth::new(db.clone());
        let target = Challenge::new_ex(db, &DEF, 100).await.unwrap();
        let session = auth.sign_in_random().await;
        let user_id = session.user_id().unwrap();

        // ---

        let mut rng = rand::thread_rng();
        let mut scores_by_time = Vec::new();
        let mut scores_by_size = Vec::new();

        for idx in 0..250 {
            let name = BotName::new(format!("bot-{idx}"));
            let hash = BotHash::empty();
            let time = rng.gen_range(1_000_000..100_000_000);
            let size = rng.gen_range(1024..128 * 1024);

            target
                .add_score(user_id, &name, &hash, Ticks::new(time), size)
                .await
                .unwrap();

            scores_by_time.push((name.clone(), time));
            scores_by_size.push((name.clone(), size));
        }

        scores_by_time.sort_by_key(|(_, time)| *time);
        scores_by_size.sort_by_key(|(_, size)| *size);

        // ---

        let scores = target
            .scores(ChallengeScoreQuery::Best { count: 10 })
            .await
            .unwrap();

        assert_eq!(10, scores.by_time.len());
        assert_eq!(10, scores.by_size.len());

        for (nth, (lhs, rhs)) in
            scores.by_time.into_iter().zip(scores_by_time).enumerate()
        {
            assert_eq!(lhs.nth, nth as u32 + 1);
            assert_eq!(lhs.bot, rhs.0);
        }

        for (nth, (lhs, rhs)) in
            scores.by_size.into_iter().zip(scores_by_size).enumerate()
        {
            assert_eq!(lhs.nth, nth as u32 + 1);
            assert_eq!(lhs.bot, rhs.0);
        }
    }
}
