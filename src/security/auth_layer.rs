// module containing all middlewares used in authorization
use axum::{body::Body, extract::State, http::{header::AUTHORIZATION, Request}, middleware::Next, response::IntoResponse};
use axum_extra::extract::{cookie::{Cookie, SameSite}, CookieJar};
use sqlx::PgPool;

use crate::{config::CONFIG, models::{database::User, errors::{ApiError, ApiResult}}};

use super::jwt::{AccessToken, RefreshToken, AuthToken};

fn extract_access_token(cookies: &CookieJar) -> ApiResult<Option<AccessToken>> {
    let cookie = cookies.get("access").map(|c| c.value());
    if let Some(c) = cookie {
        let token = AccessToken::decode(c)?;
        Ok(token)
    } else {
        Ok(None)
    }
}

fn extract_refresh_token(cookies: &CookieJar) -> ApiResult<Option<RefreshToken>> {
    let cookie = cookies.get("refresh").map(|c| c.value());
    if let Some(c) = cookie {
        let token = RefreshToken::decode(c)?;
        Ok(token)
    } else {
        Ok(None)
    }
}

async fn refresh_access_token(db: &PgPool, refresh: &RefreshToken) -> ApiResult<Option<(User, AccessToken)>> {
    let user = sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", refresh.sub)
        .fetch_optional(db)
        .await?;

    if let Some(user) = user {
        let access = AccessToken::new(refresh.sub, &user.username, user.is_admin);
        Ok(Some((user, access)))
    } else {
        Ok(None)
    }
}

// bool indicates whether the user is suspended (XD)
async fn authorize_user(db: &PgPool, cookies: CookieJar) -> ApiResult<(CookieJar, Option<AccessToken>, bool)> {
    use time::Duration;

    let access = extract_access_token(&cookies)?;

    match access {
        Some(a) => Ok((cookies, Some(a), false)),
        None => {
            let refresh = extract_refresh_token(&cookies)?.ok_or(ApiError::Unauthorized)?;
            let (user, access) = match refresh_access_token(db, &refresh).await? {
                Some(a) => a,
                None => {
                    let cookies = cookies.remove("refresh").remove("access");
                    return Ok((cookies, None, false));
                }
            };

            if user.is_suspended {
                let cookies = cookies.remove("refresh").remove("access");
                return Ok((cookies, None, true));
            }

            let cookie = Cookie::build(("access", access.encode()?))
                .domain(&CONFIG.api.cookies_domain)
                .path("/")
                .max_age(Duration::seconds(AccessToken::DURATION.num_seconds()))
                .secure(true)
                .same_site(SameSite::None)
                .build();

            let cookies = cookies.add(cookie);

            Ok((cookies, Some(access), false))
        }
    }
}

pub async fn auth_middleware(
    State((db, admin_only)): State<(PgPool, bool)>,
    cookies: CookieJar,
    mut req: Request<Body>,
    next: Next,
) -> ApiResult<impl IntoResponse> {
    // extract auth token from AUTHORIZATION header
    let auth_header = req.headers()
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));

    // if exists, check if auth token is valid (find one in database)
    if let Some(token_value) = auth_header {
        let user = sqlx::query_as!(
            User,
            "SELECT users.* FROM tokens
            JOIN users ON tokens.author_id = users.id
            WHERE tokens.value = $1",
            token_value,
        )
        .fetch_one(&db)
        .await?;

        if user.is_suspended {
            // return suspended account notification and remove cookies
            let cookies = cookies.remove("refresh").remove("access");
            let body = ApiError::AccountSuspended.into_response();
            return Ok((cookies, body));
        }

        if admin_only && !user.is_admin {
            return Err(ApiError::Forbidden);
        }

        // create access token to mimic real user
        let access = AccessToken::new(user.id, &user.username, user.is_admin);

        // this is a bit redundant so i'll have to rewrite this whole middleware some day
        req.extensions_mut().insert(access);
        let res = next.run(req).await;
        return Ok((cookies, res));
    }

    let (cookies, access, is_suspended) = authorize_user(&db, cookies).await?;
    if is_suspended {
        let body = ApiError::AccountSuspended.into_response();
        return Ok((cookies, body));
    }

    match access {
        Some(access) => {
            if admin_only && !access.is_admin {
                return Err(ApiError::Forbidden);
            }

            req.extensions_mut().insert(access);
            let res = next.run(req).await;
            Ok((cookies, res))
        }
        None => {
            let res = ApiError::Unauthorized.into_response();
            Ok((cookies, res))
        }
    }
}

