use axum::{extract::multipart, http::StatusCode, response::{IntoResponse, Response}, Json};
use convert_case::{Case, Casing};
use serde::Serialize;
use strum_macros::{AsRefStr, IntoStaticStr};

pub type ApiResult<T> = Result<T, ApiError>;

#[derive(Serialize)]
struct ErrorResponse {
    code: u16,
    id: String,
    error: String,
}

#[derive(Debug, thiserror::Error, AsRefStr, IntoStaticStr)]
pub enum ApiError {
    // validation
    #[error("Invalid username provided, only alphanumeric characters allowed")]
    InvalidUsername,
    #[error("Invalid password provided")]
    InvalidPassword,
    #[error("Invalid email address provided")]
    InvalidEmail,
    
    // auth
    #[error("Username is already taken")]
    UsernameTaken,
    #[error("Provided invite code is invalid or already used")]
    InvalidInvite,
    #[error("Invalid username or email and password combination")]
    InvalidCredentials,
    #[error("Your account is suspended!")]
    AccountSuspended,
    #[error("Provided credentials are blacklisted")]
    CredentialsBlacklisted,

    // users
    #[error("Unknown file type uploaded")]
    UnknownFileType,
    #[error("Invalid current password provided")]
    InvalidCurrentPassword,
    #[error("User with provided ID doesn't exist")]
    UserNotFound,
    
    // tokens
    #[error("The token with the specified ID doesn't exist")]
    TokenNotFound,

    // blacklist
    #[error("Blacklist with provided ID doesn't exist")]
    BlacklistNotFound,

    // internal
    #[error("Internal database error occurred")]
    Database(#[from] sqlx::Error),
    #[error("Internal JWT error occurred")]
    Token(#[from] jsonwebtoken::errors::Error),
    #[error("Error when receiving multipart form")]
    Multipart(#[from] multipart::MultipartError),
    #[error("Error occurred during IO operations")]
    Io(#[from] tokio::io::Error),

    // misc
    #[error("You are not allowed to access this resource")]
    Forbidden,
    #[error("Authentication is required or failed")]
    Unauthorized,
    #[error("Resource you tried to access doesnt exist")]
    InvalidEndpoint,
    #[error("No file has been uploaded")]
    NoFileUploaded,
}

// TODO: generate short names using strum crate
impl ApiError {
    fn short_name(&self) -> String {
        match self {
            Self::Database(_) => "database".to_string(),
            Self::Token(_) => "token".to_string(),
            Self::Multipart(_) => "multipart".to_string(),
            Self::Io(_) => "io".to_string(),
            _ => self.as_ref().to_case(Case::Kebab)
        }
    }

    fn status_code(&self) -> StatusCode {
        match self {
            Self::InvalidUsername | Self::InvalidPassword | Self::InvalidEmail | Self::InvalidInvite | Self::InvalidCredentials | Self::NoFileUploaded | Self::InvalidCurrentPassword | Self::CredentialsBlacklisted => StatusCode::BAD_REQUEST,

            Self::UsernameTaken => StatusCode::CONFLICT,
            Self::Forbidden | Self::AccountSuspended => StatusCode::FORBIDDEN,

            Self::UnknownFileType => StatusCode::UNSUPPORTED_MEDIA_TYPE,

            Self::Database(_) | Self::Token(_) | Self::Multipart(_) | Self::Io(_) => StatusCode::INTERNAL_SERVER_ERROR,

            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::InvalidEndpoint | Self::TokenNotFound | Self::UserNotFound | Self::BlacklistNotFound => StatusCode::NOT_FOUND,
        }
    }

    fn log_error(&self, status_code: StatusCode) {
        if status_code != StatusCode::INTERNAL_SERVER_ERROR {
            return;
        }

        tracing::error!("{self:?}");
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let code = self.status_code();
        let id = self.short_name();

        self.log_error(code);
        
        let body = ErrorResponse {
            code: code.as_u16(),
            id,
            error: self.to_string(),
        };


        (code, Json(body)).into_response()
    }
}
