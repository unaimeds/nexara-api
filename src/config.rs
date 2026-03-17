use std::fs;

use once_cell::sync::Lazy;
use serde::Deserialize;

use crate::CONFIG_PATH;

pub static CONFIG: Lazy<Config> = Lazy::new(|| Config::new(CONFIG_PATH));

#[derive(Clone, Deserialize)]
pub struct Config {
    pub api: Api,
    pub limits: Limits,
    pub cors: Cors,
    pub defaults: Defaults,
}

impl Config {
    pub fn new(path: &str) -> Self {
        let contents = fs::read_to_string(path).unwrap();
        let parsed = toml::from_str(&contents).unwrap();
        parsed
    }
}

#[derive(Clone, Deserialize)]
pub struct Api {
    pub bind_address: String,
    pub cookies_domain: String,
    pub base_content_url: String,
}

#[derive(Clone, Deserialize)]
pub struct Limits {
    pub max_request_bytes: usize,
}

#[derive(Clone, Deserialize)]
pub struct Cors {
    pub allow_origin: String,
}

#[derive(Clone, Deserialize)]
pub struct Defaults {
    pub default_avatar: String,
    pub private_avatar: String,
    pub private_username: String,
}