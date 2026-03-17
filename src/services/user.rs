use sqlx::PgPool;
use uuid::Uuid;

use crate::{models::{database::User, dto::PrivateUser, errors::{ApiError, ApiResult}}, security::{password::hash_password, validation::validate_email}};

pub async fn user_info(db: &PgPool, user_id: &Uuid) -> ApiResult<PrivateUser> {
    let user = sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", user_id)
        .fetch_one(db)
        .await?;
    Ok(user.into())
}

pub async fn change_password(db: &PgPool, user_id: &Uuid, new_password: &str) -> ApiResult<()> {
    // hash new password
    let password_hash = hash_password(new_password);

    // update it in database
    sqlx::query!("UPDATE users SET password = $1 WHERE id = $2", password_hash, user_id)
        .execute(db)
        .await?;
    
    Ok(())
}

pub async fn delete_avatar(db: &PgPool, user_id: &Uuid) -> ApiResult<()> {
    sqlx::query!("UPDATE users SET avatar_url = null WHERE id = $1", user_id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn change_email(db: &PgPool, user_id: &Uuid, new_email: &str) -> ApiResult<()> {
    if !validate_email(&new_email) {
        return Err(ApiError::InvalidEmail);
    }

    sqlx::query!(
        "UPDATE users SET email = $1 WHERE id = $2",
        new_email, user_id,
    )
    .execute(db)
    .await?;

    Ok(())
}

pub async fn toggle_private_profile(db: &PgPool, user_id: &Uuid, new_value: bool) -> ApiResult<()> {
    sqlx::query!("UPDATE users SET is_private = $1 WHERE id = $2", new_value, user_id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn toggle_suspend(db: &PgPool, user_id: &Uuid, new_value: bool) -> ApiResult<()> {
    sqlx::query!("UPDATE users SET is_suspended = $1 WHERE id = $2", new_value, user_id)
        .execute(db)
        .await?;
    Ok(())
}
