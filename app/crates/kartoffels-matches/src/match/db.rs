use crate::{MatchId, MatchMode, MatchSeed, MatchTheme};
use anyhow::Result;
use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use kartoffels_auth::UserId;
use kartoffels_world::prelude::BotId;
use rand::Rng;
use sqlx::SqliteTransaction;
use sqlx::prelude::FromRow;
use tracing::{debug, instrument};

#[derive(Clone, Copy, Debug)]
pub enum QueueBotAt {
    Front,
    Back,
}

#[derive(Clone, Debug, FromRow)]
pub struct PlayingBot {
    pub id: BotId,
    pub src: Vec<u8>,
}

#[instrument(skip(tx))]
pub async fn find_active_match(
    tx: &mut SqliteTransaction<'_>,
    mode: MatchMode,
    theme: MatchTheme,
) -> Result<Option<MatchId>> {
    debug!("finding active match");

    sqlx::query_scalar(
        "select id
           from match
          where mode = ? and
                theme = ? and
                finished_at is null",
    )
    .bind(mode)
    .bind(theme)
    .fetch_optional(tx.as_mut())
    .await
    .map_err(Into::into)
}

#[instrument(skip(tx))]
pub async fn count_queued_bots(
    tx: &mut SqliteTransaction<'_>,
    mode: MatchMode,
    theme: MatchTheme,
) -> Result<usize> {
    debug!("counting queued bots");

    let len: Option<u32> = sqlx::query_scalar(
        "select count(*)
           from match_queue
          where match_mode = ?
            and match_theme = ?",
    )
    .bind(mode)
    .bind(theme)
    .fetch_optional(tx.as_mut())
    .await?;

    Ok(len.unwrap_or_default() as usize)
}

#[instrument(skip(tx))]
pub async fn create_bot(
    tx: &mut SqliteTransaction<'_>,
    name: &str,
    hash: &str,
    owner: Option<UserId>,
) -> Result<BotId> {
    debug!("creating bot");

    let id = rand::thread_rng().r#gen();

    sqlx::query(
        "insert into bot (
             id,
             name,
             hash,
             owner,
             created_at
         ) values (
             ?,
             ?,
             ?,
             ?,
             ?
         )",
    )
    .bind(id)
    .bind(name)
    .bind(hash)
    .bind(owner)
    .bind(Timestamp::now().to_sqlx())
    .execute(tx.as_mut())
    .await?;

    Ok(id)
}

#[instrument(skip(tx, src))]
pub async fn queue_bot(
    tx: &mut SqliteTransaction<'_>,
    mode: MatchMode,
    theme: MatchTheme,
    id: BotId,
    src: &[u8],
    place: QueueBotAt,
) -> Result<()> {
    debug!("queueing bot");

    let uploaded_at = match place {
        QueueBotAt::Front => None,
        QueueBotAt::Back => Some(Timestamp::now().to_sqlx()),
    };

    sqlx::query(
        "insert into match_queue (
             match_mode,
             match_theme,
             bot_id,
             bot_src,
             uploaded_at
         ) values (
             ?,
             ?,
             ?,
             ?,
             ?
         )",
    )
    .bind(mode)
    .bind(theme)
    .bind(id)
    .bind(src)
    .bind(uploaded_at)
    .execute(tx.as_mut())
    .await?;

    Ok(())
}

#[instrument(skip(tx, seed))]
pub async fn create_match(
    tx: &mut SqliteTransaction<'_>,
    id: MatchId,
    mode: MatchMode,
    theme: MatchTheme,
    bots: usize,
    seed: &MatchSeed,
) -> Result<Vec<PlayingBot>> {
    debug!("creating match");

    sqlx::query(
        "insert into match (
             id,
             mode,
             theme,
             seed,
             started_at
         ) values (
             ?,
             ?,
             ?,
             ?,
             ?
         )",
    )
    .bind(id)
    .bind(mode)
    .bind(theme)
    .bind(seed.to_vec())
    .bind(Timestamp::now().to_sqlx())
    .execute(tx.as_mut())
    .await?;

    sqlx::query(
        "insert into match_bot (match_id, bot_id, bot_src, bot_score)
              select ?, bot_id, bot_src, 0
                from match_queue
               where match_mode = ?
                 and match_theme = ?
            order by uploaded_at asc nulls first
               limit ?",
    )
    .bind(id)
    .bind(mode)
    .bind(theme)
    .bind(bots as u32)
    .execute(tx.as_mut())
    .await?;

    sqlx::query(
        "delete from match_queue
               where match_mode = ?
                 and match_theme = ?
                 and bot_id in (
                         select bot_id
                           from match_bot
                          where match_id = ?
                     )",
    )
    .bind(mode)
    .bind(theme)
    .bind(id)
    .execute(tx.as_mut())
    .await?;

    find_match_bots(tx, id).await
}

#[instrument(skip(tx))]
pub async fn resume_match(
    tx: &mut SqliteTransaction<'_>,
    id: MatchId,
) -> Result<(MatchSeed, Vec<PlayingBot>)> {
    debug!("finding resumable match");

    let seed: Vec<u8> = sqlx::query_scalar(
        "    update match
                set started_at = ?
              where id = ?
          returning seed ",
    )
    .bind(Timestamp::now().to_sqlx())
    .bind(id)
    .fetch_one(tx.as_mut())
    .await?;

    sqlx::query("update match_bot set bot_score = 0 where match_id = ?")
        .bind(id)
        .execute(tx.as_mut())
        .await?;

    let seed = seed.try_into().unwrap();
    let bots = find_match_bots(tx, id).await?;

    Ok((seed, bots))
}

#[instrument(skip(tx))]
async fn find_match_bots(
    tx: &mut SqliteTransaction<'_>,
    id: MatchId,
) -> Result<Vec<PlayingBot>> {
    debug!("finding match bots");

    let bots = sqlx::query_as(
        "  select bot_id as id,
                  bot_src as src
             from match_bot
            where match_id = ?
         order by rowid asc",
    )
    .bind(id)
    .fetch_all(tx.as_mut())
    .await?;

    Ok(bots)
}

#[instrument(skip(tx))]
pub async fn inc_score(
    tx: &mut SqliteTransaction<'_>,
    match_id: MatchId,
    bot_id: BotId,
) -> Result<()> {
    debug!("incrementing score");

    sqlx::query(
        "update match_bot
            set bot_score = bot_score + 1
          where match_id = ?
            and bot_id = ?",
    )
    .bind(match_id)
    .bind(bot_id)
    .execute(tx.as_mut())
    .await?;

    Ok(())
}

#[instrument(skip(tx))]
pub async fn finish_match(
    tx: &mut SqliteTransaction<'_>,
    id: MatchId,
    winners: usize,
) -> Result<Vec<PlayingBot>> {
    debug!("finishing match");

    sqlx::query(
        "update match
            set finished_at = ?
          where id = ?",
    )
    .bind(Timestamp::now().to_sqlx())
    .bind(id)
    .execute(tx.as_mut())
    .await?;

    let winners = sqlx::query_as(
        "  select bot_id as id,
                  bot_src as src
             from match_bot
            where match_id = ?
         order by bot_score desc
            limit ?",
    )
    .bind(id)
    .bind(winners as i32)
    .fetch_all(tx.as_mut())
    .await?;

    sqlx::query(
        "update match_bot
            set bot_src = null
          where match_id = ?",
    )
    .bind(id)
    .execute(tx.as_mut())
    .await?;

    Ok(winners)
}
