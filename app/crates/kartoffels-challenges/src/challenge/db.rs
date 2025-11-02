use super::{ChallengeScore, ChallengeScoreQuery};
use crate::Challenge;
use anyhow::{Context, Result};
use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use kartoffels_auth::UserId;
use kartoffels_world::prelude::{BotHash, BotId, BotName};
use rand::Rng;
use sqlx::SqliteTransaction;
use tracing::instrument;

#[instrument(skip_all)]
pub async fn init(tx: &mut SqliteTransaction<'_>, id: &str) -> Result<()> {
    sqlx::query(
        "insert into challenge (
             id,
             scores
         ) values (
             ?,
             0
         ) on conflict (id) do nothing",
    )
    .bind(id)
    .execute(tx.as_mut())
    .await?;

    Ok(())
}

#[instrument(skip_all)]
pub async fn create_bot(
    tx: &mut SqliteTransaction<'_>,
    user_id: UserId,
    name: &BotName,
    hash: &BotHash,
) -> Result<BotId> {
    let id: BotId = rand::thread_rng().r#gen();

    sqlx::query(
        "insert into bot (
             id,
             name,
             hash,
             user_id,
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
    .bind(user_id)
    .bind(Timestamp::now().to_sqlx())
    .execute(tx.as_mut())
    .await?;

    Ok(id)
}

#[instrument(skip_all)]
pub async fn create_score(
    tx: &mut SqliteTransaction<'_>,
    chl_id: &str,
    bot_id: BotId,
    user_id: UserId,
    time: i64,
    size: i64,
) -> Result<()> {
    sqlx::query(
        "insert into challenge_score (
             chl_id,
             bot_id,
             user_id,
             time,
             size,
             created_at
         ) values (
             ?,
             ?,
             ?,
             ?,
             ?,
             ?
         )",
    )
    .bind(chl_id)
    .bind(bot_id)
    .bind(user_id)
    .bind(time)
    .bind(size)
    .bind(Timestamp::now().to_sqlx())
    .execute(tx.as_mut())
    .await?;

    sqlx::query("update challenge set scores = scores + 1 where id = ?")
        .bind(chl_id)
        .execute(tx.as_mut())
        .await?;

    Ok(())
}

#[instrument(skip_all)]
pub async fn refresh_score_ranks(
    tx: &mut SqliteTransaction<'_>,
    chl_id: &str,
    metric: &str,
    value: i64,
) -> Result<()> {
    let count: i64 =
        sqlx::query_scalar("select scores from challenge where id = ?")
            .bind(chl_id)
            .fetch_one(tx.as_mut())
            .await
            .context("couldn't fetch score count")?;

    let last_ranked = {
        let sql = format!(
            "
            select max(s.{metric})
              from challenge_score s
             where s.chl_id = ?
               and s.{metric}_rank is not null
            "
        );

        sqlx::query_scalar(&sql)
            .bind(chl_id)
            .fetch_one(tx.as_mut())
            .await
            .context("couldn't fetch last ranked score")?
    };

    if count > Challenge::MAX_RANKED_SCORES && value >= last_ranked {
        return Ok(());
    }

    eprintln!("!   count={count}, last={last_ranked}, curr={value}");

    // ---

    let sql = format!(
        "
        update challenge_score
           set {metric}_rank = null
         where chl_id = ?
           and {metric}_rank is not null
        "
    );

    sqlx::query(&sql)
        .bind(chl_id)
        .execute(tx.as_mut())
        .await
        .context("couldn't clear score ranks")?;

    // ---

    let sql = format!(
        "
        with ranked_challenge_score as (
              select dense_rank() over (
                         order by {metric} asc
                     ) rank,
                     s.bot_id,
                     s.{metric} as score
                from challenge_score s
               where s.chl_id = ?
            order by {metric} asc
               limit {}
        )
        update challenge_score
           set {metric}_rank = rs.rank
          from ranked_challenge_score rs
         where challenge_score.chl_id = ?
           and challenge_score.bot_id = rs.bot_id
        ",
        Challenge::MAX_RANKED_SCORES
    );

    sqlx::query(&sql)
        .bind(chl_id)
        .bind(chl_id)
        .execute(tx.as_mut())
        .await
        .context("couldn't calculate new score ranks")?;

    Ok(())
}

#[instrument(skip_all)]
pub async fn scores(
    tx: &mut SqliteTransaction<'_>,
    chl_id: &str,
    query: ChallengeScoreQuery,
    metric: &str,
) -> sqlx::Result<Vec<ChallengeScore>> {
    let cond = match query {
        ChallengeScoreQuery::Best => "",
        ChallengeScoreQuery::BestOf(_) => "and s.user_id = ?".into(),
        ChallengeScoreQuery::BestIncluding(..) => todo!(),
    };

    let sql = format!(
        "
            select {metric}_rank as rank,
                   b.name as bot,
                   u.name as user,
                   s.{metric} as score
              from challenge_score s
        inner join bot b on b.id = s.bot_id
        inner join user u on u.id = s.user_id
             where s.chl_id = ? {cond}
          order by {metric}_rank asc
             limit 5
        ",
    );

    let query = match query {
        ChallengeScoreQuery::Best => sqlx::query_as(&sql).bind(chl_id),
        ChallengeScoreQuery::BestOf(user_id) => {
            sqlx::query_as(&sql).bind(chl_id).bind(user_id)
        }
        ChallengeScoreQuery::BestIncluding(..) => todo!(),
    };

    query.fetch_all(tx.as_mut()).await
}
