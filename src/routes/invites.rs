use axum::{extract::State, Json};
use sqlx::PgPool;

use crate::{models::{database::Invite, errors::ApiResult}, utils::{random_number, random_string}};

pub async fn invite_list(State(db): State<PgPool>) -> ApiResult<Json<Vec<Invite>>> {
    let invites = sqlx::query_as!(Invite, "SELECT * FROM invites")
        .fetch_all(&db)
        .await?;
    Ok(Json(invites))
}

pub async fn create_invite(State(db): State<PgPool>) -> ApiResult<Json<Invite>> {
    let code = format!("nexara-{}-{}", random_string(20), random_number(100000, 1000000));
    let invite = sqlx::query_as!(Invite, "INSERT INTO invites (code) VALUES ($1) RETURNING *", code)
        .fetch_one(&db)
        .await?;
    Ok(Json(invite))
}
