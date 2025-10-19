mod db;

use anyhow::Result;
use futures::future::BoxFuture;
use kartoffels_auth::UserId;
use kartoffels_database::Database;
use kartoffels_ui::MsgLine;
use kartoffels_world::prelude::BotId;
use kartoffels_world_ui::ViewCtrl;
use kartoffels_worlds::Worlds;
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

    // TODO
    pub async fn best_scores(&self) -> Result<ChallengeScores> {
        Ok(Default::default())
    }

    // TODO
    pub async fn user_scores(&self, _id: UserId) -> Result<ChallengeScores> {
        Ok(Default::default())
    }

    pub async fn submit(&self, _src: Vec<u8>) -> Result<()> {
        todo!();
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
    pub run: fn(&Worlds, ViewCtrl) -> BoxFuture<Result<()>>,
}

#[derive(Clone, Debug, Default)]
pub struct ChallengeScores {
    pub by_size: Vec<ChallengeScore>,
    pub by_time: Vec<ChallengeScore>,
}

#[derive(Clone, Debug)]
pub struct ChallengeScore {
    pub id: BotId,
    pub name: String,
    pub score: String,
}
