use axum::{extract::{Path, State}, http::StatusCode, Extension, Json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{models::{database::ApiToken, errors::{ApiError, ApiResult}}, security::jwt::AccessToken, utils::random_string};

pub async fn user_tokens(
    State(db): State<PgPool>,
    token: Extension<AccessToken>,
) -> ApiResult<Json<Vec<ApiToken>>> {
    let tokens = sqlx::query_as!(ApiToken, "SELECT * FROM tokens WHERE author_id = $1", token.sub)
        .fetch_all(&db)
        .await?;
    Ok(Json(tokens))
}

pub async fn create_token(
    State(db): State<PgPool>,
    token: Extension<AccessToken>,
) -> ApiResult<Json<ApiToken>> {
    let value = random_string(32);
    let token = sqlx::query_as!(
        ApiToken,
        "INSERT INTO tokens (value, author_id) VALUES ($1, $2) RETURNING *",
        value, token.sub,
    )
    .fetch_one(&db)
    .await?;
    Ok(Json(token))
}

pub async fn delete_token(
    State(db): State<PgPool>,
    auth_token: Extension<AccessToken>,
    Path(token_id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    let api_token = sqlx::query!("SELECT author_id FROM tokens WHERE id = $1", token_id)
        .fetch_optional(&db)
        .await?
        .ok_or(ApiError::TokenNotFound)?;

    // check if token belongs to the invoker OR is an admin
    if api_token.author_id != auth_token.sub && !auth_token.is_admin {
        // for security reasons i feel like its better to return not found rather than unauthorized
        return Err(ApiError::TokenNotFound);
    }

    // delete token
    sqlx::query!("DELETE FROM tokens WHERE id = $1", token_id)
        .execute(&db)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}
