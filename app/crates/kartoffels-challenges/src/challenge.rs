mod db;

use anyhow::Result;
use futures::future::BoxFuture;
use kartoffels_auth::UserId;
use kartoffels_cpu::Firmware;
use kartoffels_database::Database;
use kartoffels_ui::MsgLine;
use kartoffels_world::prelude::Ticks;
use kartoffels_world_ui::ViewCtrl;
use kartoffels_worlds::World;
use std::ops::Deref;
use std::sync::LazyLock;
use termwiz::input::KeyCode;

#[derive(Debug)]
pub struct Challenge {
    db: Database,
    def: &'static ChallengeDef,
}

impl Challenge {
    pub fn new(db: Database, def: &'static ChallengeDef) -> Self {
        Self { db, def }
    }

    pub async fn add_score(&self) -> Result<SubmittedScore> {
        todo!();
    }

    pub async fn leaderboard(
        &self,
        _user: Option<UserId>,
    ) -> Result<ChallengeLeaderboard> {
        Ok(Default::default())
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

#[derive(Clone, Debug, Default)]
pub struct ChallengeLeaderboard {
    pub by_size: Vec<ChallengeScore>,
    pub by_time: Vec<ChallengeScore>,
}

#[derive(Clone, Debug)]
pub struct ChallengeScore {
    pub bot: String,
    pub user: String,
    pub score: String,
}

#[derive(Clone, Debug)]
pub struct SubmittedScore {
    pub nth_by_time: usize,
    pub nth_by_size: usize,
}
