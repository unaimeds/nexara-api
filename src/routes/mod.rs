mod auth;
mod users;
mod invites;
mod tokens;
mod blacklist;

use axum::{extract::DefaultBodyLimit, middleware, routing::{delete, get, patch, post, put}, Router};
use sqlx::PgPool;
use tower_http::{cors::CorsLayer, limit::RequestBodyLimitLayer, services::ServeDir};

use crate::{config::CONFIG, models::errors::ApiError, security::auth_layer::auth_middleware};

pub fn router(db: PgPool) -> Router {
    let public_router = Router::new()
        // auth
        .route("/register", post(auth::register))
        .route("/login", post(auth::login))
        // users
        .route("/users", get(users::user_list));

    let authorized_router = Router::new()
        // self routes 
        .route("/users/me", get(users::user_info))
        .route("/users/me/password", patch(users::change_password))
        .route("/users/me/email", patch(users::change_email))
        .route("/users/me/avatar", post(users::update_avatar).delete(users::delete_avatar))
        .route("/users/me/private", put(users::enable_private_profile).delete(users::disable_private_profile))

        // tokens
        .route("/tokens", get(tokens::user_tokens).post(tokens::create_token))
        .route("/tokens/{id}", delete(tokens::delete_token))

        .layer(middleware::from_fn_with_state((db.clone(), false), auth_middleware));

    let admin_router = Router::new()
        .route("/invites", get(invites::invite_list).post(invites::create_invite))

        // users
        .route("/users/{user_id}", get(users::admin_user_info).delete(users::admin_delete_account))
        .route("/users/{user_id}/password", patch(users::admin_change_password))
        .route("/users/{user_id}/email", patch(users::admin_change_email))
        .route("/users/{user_id}/avatar", delete(users::admin_delete_avatar))
        .route("/users/{user_id}/private", put(users::admin_enable_private_profile).delete(users::admin_disable_private_profile))
        .route("/users/{user_id}/tokens", get(users::admin_user_tokens))

        .route("/users/{user_id}/suspend", put(users::admin_suspend_user).delete(users::admin_unsuspend_user))
        .route("/users/{user_id}/blacklist", post(users::admin_blacklist_user))

        // blacklist
        .route("/blacklist", get(blacklist::blacklisted_credentials))
        .route("/blacklist/{blacklist_id}", delete(blacklist::delete_blacklist))

        .layer(middleware::from_fn_with_state((db.clone(), true), auth_middleware));


    Router::new()
        .merge(public_router)
        .merge(authorized_router)
        .merge(admin_router)
        .fallback(not_found)
        .nest_service("/public", ServeDir::new("public"))
        .with_state(db)
        .layer((
            DefaultBodyLimit::disable(),
            RequestBodyLimitLayer::new(CONFIG.limits.max_request_bytes),
            CorsLayer::very_permissive(),
        ))
}

async fn not_found() -> ApiError {
    ApiError::InvalidEndpoint
}
