use axum::{extract::State, http::{header::SET_COOKIE, StatusCode}, response::{AppendHeaders, IntoResponse}, Json};
use sqlx::PgPool;

use crate::{config::CONFIG, models::{dto::{UserLogin, UserRegister}, errors::{ApiError, ApiResult}}, security::{jwt::{AccessToken, AuthToken, RefreshToken}, password::{hash_password, verify_password}, validation::{validate_email, validate_password, validate_username}}};

pub async fn register(
    State(db): State<PgPool>,
    creds: Json<UserRegister>,
) -> ApiResult<StatusCode> {
    // validate credentials
    if !validate_username(&creds.username) {
        return Err(ApiError::InvalidUsername);
    }

    if !validate_password(&creds.password) {
        return Err(ApiError::InvalidPassword);
    }

    if !validate_email(&creds.email) {
        return Err(ApiError::InvalidEmail);
    }

    // check if invite code exists and is not used
    let invite = sqlx::query!("SELECT id FROM invites WHERE code = $1 AND is_used = false LIMIT 1", creds.invite_code)
        .fetch_optional(&db)
        .await?
        .ok_or(ApiError::InvalidInvite)?;

    // check if credentials are blacklisted
    let is_blacklisted = sqlx::query!(
        "SELECT 1 AS e FROM blacklisted_credentials WHERE username = $1 OR email = $2 LIMIT 1",
        creds.username, creds.email,
    )
    .fetch_optional(&db)
    .await?;

    if is_blacklisted.is_some() {
        return Err(ApiError::CredentialsBlacklisted);
    }

    // check if username is available
    let lower_name = creds.username.to_lowercase();
    let user = sqlx::query!("SELECT 1 AS e FROM users WHERE username = $1 LIMIT 1", lower_name)
        .fetch_optional(&db)
        .await?;

    if user.is_some() {
        return Err(ApiError::UsernameTaken);
    }

    let mut tx = db.begin().await?;

    // insert user into the database
    let password = hash_password(&creds.password);
    sqlx::query!(
        "INSERT INTO users (username, email, password, invite_id) VALUES ($1, $2, $3, $4)",
        creds.username, creds.email, password, invite.id,
    )
    .execute(&mut *tx)
    .await?;

    // mark invite code as used
    sqlx::query!("UPDATE invites SET is_used = true WHERE id = $1", invite.id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    Ok(StatusCode::CREATED)
}

pub async fn login(
    State(db): State<PgPool>,
    creds: Json<UserLogin>,
) -> ApiResult<impl IntoResponse> {
    // check if username or email matches any user
    let user = sqlx::query!(
        "SELECT id, username, password, is_admin, is_suspended FROM users WHERE username = $1 OR email = $1",
        creds.username_or_email,
    )
    .fetch_optional(&db)
    .await?
    .ok_or(ApiError::InvalidCredentials)?;

    // verify password
    if !verify_password(&creds.password, &user.password) {
        return Err(ApiError::InvalidCredentials);
    }

    // check if account is suspended
    if user.is_suspended {
        return Err(ApiError::AccountSuspended);
    }

    // create tokens
    let access = AccessToken::new(user.id, &user.username, user.is_admin);
    let refresh = RefreshToken::new(user.id);

    // set tokens in cookies
    let headers = AppendHeaders([
        (
            SET_COOKIE,
            format!(
                "access={}; Domain={}; Path=/; Max-Age={}; Secure; SameSite=None;",
                access.encode()?, &CONFIG.api.cookies_domain, AccessToken::DURATION.num_seconds(),
            )
        ),
        (
            SET_COOKIE,
            format!(
                "refresh={}; Domain={}; Path=/; Max-Age={}; Secure; SameSite=None;",
                refresh.encode()?, &CONFIG.api.cookies_domain, RefreshToken::DURATION.num_seconds(),
            )
        ),
    ]);

    Ok((StatusCode::OK, headers))
}
