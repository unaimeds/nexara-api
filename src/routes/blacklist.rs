use axum::{extract::{Path, State}, http::StatusCode, Json};
use sqlx::PgPool;

use crate::models::{database::BlacklistedCredentials, errors::{ApiError, ApiResult}};

pub async fn blacklisted_credentials(State(db): State<PgPool>) -> ApiResult<Json<Vec<BlacklistedCredentials>>> {
    let creds = sqlx::query_as!(BlacklistedCredentials, "SELECT * FROM blacklisted_credentials")
        .fetch_all(&db)
        .await?;
    Ok(Json(creds))
}

pub async fn delete_blacklist(
    State(db): State<PgPool>,
    Path(blacklist_id): Path<i32>,
) -> ApiResult<StatusCode> {
    // check if blacklist exists
    sqlx::query!("SELECT 1 AS e FROM blacklisted_credentials WHERE id = $1", blacklist_id)
        .fetch_optional(&db)
        .await?
        .ok_or(ApiError::BlacklistNotFound)?;

    // delete blacklist
    sqlx::query!("DELETE FROM blacklisted_credentials WHERE id = $1", blacklist_id)
        .execute(&db)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}
