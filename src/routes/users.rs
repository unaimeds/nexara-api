use axum::{extract::{Multipart, Path, State}, http::StatusCode, Extension, Json};
use sqlx::PgPool;
use tokio::{fs::File, io::AsyncWriteExt};
use uuid::Uuid;

use crate::{models::{database::{ApiToken, User}, dto::{AdminChangeEmail, AdminChangePassword, ChangeEmail, ChangePassword, PrivateUser, PublicUser}, errors::{ApiError, ApiResult}}, security::{jwt::AccessToken, password::verify_password}, services::user_service};

async fn user_exists(db: &PgPool, user_id: &Uuid) -> ApiResult<bool> {
    let exists = sqlx::query!("SELECT 1 AS e FROM users WHERE id = $1", user_id)
        .fetch_optional(db)
        .await?
        .is_some();
    Ok(exists)
}

// ------ PUBLIC ENDPOINTS ------
pub async fn user_list(State(db): State<PgPool>) -> ApiResult<Json<Vec<PublicUser>>> {
    // fetch all users no matter their privacy setting
    let users = sqlx::query_as!(User, "SELECT * FROM users")
        .fetch_all(&db)
        .await?;

    // convert to public users
    let public_users = users.into_iter().map(PublicUser::from).collect();

    Ok(Json(public_users))
}

// ------ PRIVATE ENDPOINTS ------
pub async fn user_info(
    State(db): State<PgPool>,
    token: Extension<AccessToken>,
) -> ApiResult<Json<PrivateUser>> {
    let info = user_service::user_info(&db, &token.sub).await?;
    Ok(Json(info))
}

pub async fn admin_user_info(
    State(db): State<PgPool>,
    Path(user_id): Path<Uuid>,
) -> ApiResult<Json<PrivateUser>> {
    if !user_exists(&db, &user_id).await? {
        return Err(ApiError::UserNotFound);
    }

    let info = user_service::user_info(&db, &user_id).await?;
    Ok(Json(info))
}

pub async fn admin_delete_account(
    State(db): State<PgPool>,
    Path(user_id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    if !user_exists(&db, &user_id).await? {
        return Err(ApiError::UserNotFound);
    }

    sqlx::query!("DELETE FROM users WHERE id = $1", user_id)
        .execute(&db)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn update_avatar(
    State(db): State<PgPool>,
    token: Extension<AccessToken>,
    mut multipart: Multipart,
) -> ApiResult<StatusCode> {
    while let Some(field) = multipart.next_field().await? {
        if field.name() == Some("avatar") {
            // read file bytes
            let data = field.bytes().await?;

            // infer MIME type
            let mime = infer::get(&data).ok_or(ApiError::UnknownFileType)?;

            // check if it's either jpeg or png
            if mime.mime_type() != "image/png" && mime.mime_type() != "image/jpeg" {
                return Err(ApiError::UnknownFileType);
            }

            // construct file name
            let file_name = format!("{}.{}", Uuid::new_v4(), mime.extension());
            let file_path = format!("/avatars/{file_name}"); // path relative to content directory

            // save avatar to disk
            let mut file = File::create(format!("public{file_path}")).await?;
            file.write_all(&data).await?;

            // update user's avatar url
            sqlx::query!(
                "UPDATE users SET avatar_url = $1 WHERE id = $2",
                file_path, token.sub,
            )
            .execute(&db)
            .await?;

            return Ok(StatusCode::NO_CONTENT);
        }
    }

    Err(ApiError::NoFileUploaded)
}

pub async fn delete_avatar(
    State(db): State<PgPool>,
    token: Extension<AccessToken>,
) -> ApiResult<StatusCode> {
    user_service::delete_avatar(&db, &token.sub).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_delete_avatar(
    State(db): State<PgPool>,
    Path(user_id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    if !user_exists(&db, &user_id).await? {
        return Err(ApiError::UserNotFound);
    }

    user_service::delete_avatar(&db, &user_id).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn change_password(
    State(db): State<PgPool>,
    token: Extension<AccessToken>,
    creds: Json<ChangePassword>,
) -> ApiResult<StatusCode> {
    let user = sqlx::query!("SELECT password FROM users WHERE id = $1", token.sub)
        .fetch_one(&db)
        .await?;

    // check if old password is valid
    if !verify_password(&creds.current_password, &user.password) {
        return Err(ApiError::InvalidCurrentPassword);
    }

    user_service::change_password(&db, &token.sub, &creds.new_password).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_change_password(
    State(db): State<PgPool>,
    Path(user_id): Path<Uuid>,
    creds: Json<AdminChangePassword>,
) -> ApiResult<StatusCode> {
    user_service::change_password(&db, &user_id, &creds.new_password).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn change_email(
    State(db): State<PgPool>,
    token: Extension<AccessToken>,
    creds: Json<ChangeEmail>,
) -> ApiResult<StatusCode> {
    // validate password
    let user = sqlx::query!("SELECT password FROM users WHERE id = $1", token.sub)
        .fetch_one(&db)
        .await?;

    if !verify_password(&creds.password, &user.password) {
        return Err(ApiError::InvalidCurrentPassword);
    }

    user_service::change_email(&db, &token.sub, &creds.new_email).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_change_email(
    State(db): State<PgPool>,
    Path(user_id): Path<Uuid>,
    creds: Json<AdminChangeEmail>,
) -> ApiResult<StatusCode> {
    if !user_exists(&db, &user_id).await? {
        return Err(ApiError::UserNotFound);
    }

    user_service::change_email(&db, &user_id, &creds.new_email).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn enable_private_profile(
    State(db): State<PgPool>,
    token: Extension<AccessToken>,
) -> ApiResult<StatusCode> {
    user_service::toggle_private_profile(&db, &token.sub, true).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_enable_private_profile(
    State(db): State<PgPool>,
    Path(user_id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    if !user_exists(&db, &user_id).await? {
        return Err(ApiError::UserNotFound);
    }

    user_service::toggle_private_profile(&db, &user_id, true).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn disable_private_profile(
    State(db): State<PgPool>,
    token: Extension<AccessToken>,
) -> ApiResult<StatusCode> {
    user_service::toggle_private_profile(&db, &token.sub, false).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_disable_private_profile(
    State(db): State<PgPool>,
    Path(user_id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    if !user_exists(&db, &user_id).await? {
        return Err(ApiError::UserNotFound);
    }

    user_service::toggle_private_profile(&db, &user_id, false).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_user_tokens(
    State(db): State<PgPool>,
    Path(user_id): Path<Uuid>,
) -> ApiResult<Json<Vec<ApiToken>>> {
    if !user_exists(&db, &user_id).await? {
        return Err(ApiError::UserNotFound);
    }

    let tokens = sqlx::query_as!(ApiToken, "SELECT * FROM tokens WHERE author_id = $1", user_id)
        .fetch_all(&db)
        .await?;

    Ok(Json(tokens))
}

pub async fn admin_suspend_user(
    State(db): State<PgPool>,
    Path(user_id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    if !user_exists(&db, &user_id).await? {
        return Err(ApiError::UserNotFound);
    }

    user_service::toggle_suspend(&db, &user_id, true).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_unsuspend_user(
    State(db): State<PgPool>,
    Path(user_id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    if !user_exists(&db, &user_id).await? {
        return Err(ApiError::UserNotFound);
    }

    user_service::toggle_suspend(&db, &user_id, false).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_blacklist_user(
    State(db): State<PgPool>,
    Path(user_id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    // check if user exists
    if !user_exists(&db, &user_id).await? {
        return Err(ApiError::UserNotFound);
    }

    let mut tx = db.begin().await?;

    // delete user account
    let user = sqlx::query_as!(User, "DELETE FROM users WHERE id = $1 RETURNING *", user_id)
        .fetch_one(&mut *tx)
        .await?;

    // add his credentials to the blacklist
    sqlx::query!(
        "INSERT INTO blacklisted_credentials (username, email) VALUES ($1, $2)",
        user.username, user.email,
    )
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(StatusCode::NO_CONTENT)
}
