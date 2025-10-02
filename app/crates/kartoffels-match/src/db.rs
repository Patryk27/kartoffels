use crate::{MatchId, MatchMode, MatchSeed, MatchTheme};
use anyhow::Result;
use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use kartoffels_auth::UserId;
use kartoffels_world::prelude::BotId;
use sqlx::SqliteTransaction;
use sqlx::prelude::FromRow;
use tracing::{debug, instrument};

#[derive(Clone, Debug, FromRow)]
pub struct Bot {
    pub id: BotId,
    pub src: Vec<u8>,
}

#[instrument(skip(tx))]
pub async fn find_active_match(
    tx: &mut SqliteTransaction<'_>,
    mode: MatchMode,
    theme: MatchTheme,
) -> Result<Option<MatchId>> {
    debug!("running query");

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
) -> Result<u32> {
    debug!("running query");

    let len = sqlx::query_scalar(
        "select count(*)
           from match_queue
          where match_mode = ?
            and match_theme = ?",
    )
    .bind(mode)
    .bind(theme)
    .fetch_optional(tx.as_mut())
    .await?;

    Ok(len.unwrap_or_default())
}

#[allow(clippy::too_many_arguments)]
#[instrument(skip(tx, src))]
pub async fn submit_bot(
    tx: &mut SqliteTransaction<'_>,
    mode: MatchMode,
    theme: MatchTheme,
    id: BotId,
    name: &str,
    hash: &str,
    owner: Option<UserId>,
    src: &[u8],
) -> Result<()> {
    debug!("running query");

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
    .bind(Timestamp::now().to_sqlx())
    .execute(tx.as_mut())
    .await?;

    Ok(())
}

#[instrument(skip(tx, seed))]
pub async fn start_match(
    tx: &mut SqliteTransaction<'_>,
    id: MatchId,
    mode: MatchMode,
    theme: MatchTheme,
    seed: &MatchSeed,
) -> Result<Vec<Bot>> {
    debug!("running query");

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
            order by uploaded_at asc
               limit 128",
    )
    .bind(id)
    .bind(mode)
    .bind(theme)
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
) -> Result<(MatchSeed, Vec<Bot>)> {
    debug!("running query");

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

    let seed = seed.try_into().unwrap();
    let bots = find_match_bots(tx, id).await?;

    Ok((seed, bots))
}

#[instrument(skip(tx))]
async fn find_match_bots(
    tx: &mut SqliteTransaction<'_>,
    id: MatchId,
) -> Result<Vec<Bot>> {
    debug!("running query");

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
pub async fn finish_match(
    tx: &mut SqliteTransaction<'_>,
    id: MatchId,
    winners: usize,
) -> Result<Vec<Bot>> {
    debug!("running query");

    sqlx::query(
        "update match
            set finished_at = ?
          where id = ?",
    )
    .bind(Timestamp::now().to_sqlx())
    .bind(id)
    .execute(tx.as_mut())
    .await?;

    let bots = sqlx::query_as(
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

    Ok(bots)
}
