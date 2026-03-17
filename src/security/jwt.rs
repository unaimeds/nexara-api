use chrono::{Duration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use uuid::Uuid;

use crate::models::errors::ApiResult;

const JWT_ALGORITHM: Algorithm = Algorithm::ES256;

const ACCESS_PRIV: &[u8] = include_bytes!("../../keys/access_priv.pem");
const ACCESS_PUB: &[u8] = include_bytes!("../../keys/access_pub.pem");
const REFRESH_PRIV: &[u8] = include_bytes!("../../keys/refresh_priv.pem");
const REFRESH_PUB: &[u8] = include_bytes!("../../keys/refresh_pub.pem");

// ------ TRAITS ------
pub trait AuthToken: Serialize + DeserializeOwned {
    const DURATION: Duration;

    fn encode(&self) -> ApiResult<String>;
    fn decode(token: &str) -> ApiResult<Option<Self>> where Self: Sized;
}

// ------ REFRESH TOKEN ------
#[derive(Serialize, Deserialize)]
pub struct RefreshToken {
    pub sub: Uuid,
    pub exp: i64,
}

impl RefreshToken {
    pub fn new(sub: Uuid) -> Self {
        let exp = (Utc::now() + Self::DURATION).timestamp();
        Self { sub, exp }
    }
}

impl AuthToken for RefreshToken {
    const DURATION: Duration = Duration::days(3);

    fn encode(&self) -> ApiResult<String> {
        let key = EncodingKey::from_ec_pem(REFRESH_PRIV)?;
        let encoded = jsonwebtoken::encode(&Header::new(JWT_ALGORITHM), &self, &key)?;
        Ok(encoded)
    }

    fn decode(token: &str) -> ApiResult<Option<Self>> where Self: Sized {
        let key = DecodingKey::from_ec_pem(REFRESH_PUB)?;
        let decoded = jsonwebtoken::decode(token, &key, &Validation::new(JWT_ALGORITHM)).ok();
        Ok(decoded.map(|d| d.claims))
    }
}

// ------ ACCESS TOKEN ------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccessToken {
    pub sub: Uuid,
    pub username: String,
    pub is_admin: bool,
    pub exp: i64,
}

impl AccessToken {
    pub fn new(sub: Uuid, username: &str, is_admin: bool) -> Self {
        let exp = (Utc::now() + Self::DURATION).timestamp();
        Self { sub, username: username.to_string(), is_admin, exp }
    }
}

impl AuthToken for AccessToken {
    const DURATION: Duration = Duration::minutes(5);

    fn encode(&self) -> ApiResult<String> {
        let key = EncodingKey::from_ec_pem(ACCESS_PRIV)?;
        let encoded = jsonwebtoken::encode(&Header::new(JWT_ALGORITHM), &self, &key)?;
        Ok(encoded)
    }

    fn decode(token: &str) -> ApiResult<Option<Self>> where Self: Sized {
        let key = DecodingKey::from_ec_pem(ACCESS_PUB)?;
        let decoded = jsonwebtoken::decode(token, &key, &Validation::new(JWT_ALGORITHM)).ok();
        Ok(decoded.map(|d| d.claims))
    }
}
