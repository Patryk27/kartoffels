use crate::System;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use kartoffels_auth::SessionId;
use tokio_util::sync::CancellationToken;

pub async fn handle(
    State((system, _)): State<(System, CancellationToken)>,
    Path(id): Path<SessionId>,
    body: Bytes,
) -> impl IntoResponse {
    let result = system.auth.get_session(id).await.map(|session| {
        session.with(|session| session.complete_upload(body.to_vec()))
    });

    match result {
        Ok(Ok(())) => StatusCode::CREATED,
        Ok(Err(())) => StatusCode::GONE,
        Err(_) => StatusCode::NOT_FOUND,
    }
}
