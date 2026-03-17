use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::config::CONFIG;

use super::database::User;

// AUTH
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserRegister {
    pub username: String,
    pub email: String,
    pub password: String,
    pub invite_code: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserLogin {
    pub username_or_email: String,
    pub password: String,
}

// USERS
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicUser {
    pub username: String,
    pub avatar_url: String,
}

impl From<User> for PublicUser {
    fn from(user: User) -> Self {
        let username = if user.is_private { CONFIG.defaults.private_username.clone() } else { user.username };
        let avatar_path = if user.is_private {
            CONFIG.defaults.private_avatar.clone()
        } else {
            user.avatar_url.unwrap_or(CONFIG.defaults.default_avatar.clone())
        };

        Self {
            username,
            avatar_url: format!("{}{avatar_path}", CONFIG.api.base_content_url),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrivateUser { // the view layer of a user, only used for self routes
    pub username: String,
    pub email: String,
    pub avatar_url: String,
    pub is_admin: bool,
    pub created_at: DateTime<Utc>,
}

impl From<User> for PrivateUser {
    fn from(user: User) -> Self {
        // check if user has avatar set, if not then set the default one
        let avatar_url = format!(
            "{}{}",
            CONFIG.api.base_content_url,
            user.avatar_url.unwrap_or(CONFIG.defaults.default_avatar.clone()),
        );

        Self {
            username: user.username,
            email: user.email,
            avatar_url,
            is_admin: user.is_admin,
            created_at: user.created_at,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangePassword {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminChangePassword {
    pub new_password: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeEmail {
    pub password: String,
    pub new_email: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminChangeEmail {
    pub new_email: String,
}