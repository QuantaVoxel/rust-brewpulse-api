use std::sync::OnceLock;

use figment::Figment;
use figment::providers::{Env, Serialized};
use serde::{Deserialize, Serialize};

mod log_config;
pub use log_config::LogConfig;
mod db_config;
pub use db_config::DbConfig;

pub static CONFIG: OnceLock<ServerConfig> = OnceLock::new();
static CONFIG_INIT: std::sync::Once = std::sync::Once::new();

fn env_var_non_empty(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
}

fn parse_env<T: std::str::FromStr>(key: &str) -> Option<T> {
    env_var_non_empty(key).and_then(|v| v.parse::<T>().ok())
}

pub fn init() {
    CONFIG_INIT.call_once(init_inner);
}

fn init_inner() {
    let _ = dotenvy::dotenv();

    let raw_config = Figment::new()
        .merge(Serialized::defaults(ServerConfig::default()))
        .merge(Env::prefixed("APP_").split("__").global());

    let mut config = match raw_config.extract::<ServerConfig>() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("It looks like your config is invalid. The following error occurred: {e}");
            std::process::exit(1);
        }
    };

    // Standard flat .env / environment variable bindings
    if let Some(addr) = env_var_non_empty("LISTEN_ADDR") {
        config.listen_addr = addr;
    }

    if let Some(url) = env_var_non_empty("DATABASE_URL") {
        config.db.url = url;
    }
    if let Some(v) = parse_env::<u32>("DB_MIN_CONNECTIONS") {
        config.db.min_connections = v;
    }
    if let Some(v) = parse_env::<u32>("DB_MAX_CONNECTIONS") {
        config.db.max_connections = v;
    }
    if let Some(v) = parse_env::<u32>("DB_IDLE_TIMEOUT") {
        config.db.idle_timeout = v;
    }
    if let Some(v) = parse_env::<u32>("DB_CONNECT_TIMEOUT") {
        config.db.connect_timeout = v;
    }
    if let Some(v) = parse_env::<bool>("DB_SQLX_LOGGING") {
        config.db.sqlx_logging = v;
    }

    if let Some(secret) = env_var_non_empty("JWT_SECRET") {
        config.jwt.secret = secret;
    }
    if let Some(expiry) = parse_env::<i64>("JWT_EXPIRY") {
        config.jwt.expiry = expiry;
    }

    if let Some(v) = env_var_non_empty("LOG_FILTER_LEVEL") {
        config.log.filter_level = v;
    }
    if let Some(v) = parse_env::<bool>("LOG_WITH_ANSI") {
        config.log.with_ansi = v;
    }
    if let Some(v) = parse_env::<bool>("LOG_STDOUT") {
        config.log.stdout = v;
    }
    if let Some(v) = env_var_non_empty("LOG_DIRECTORY") {
        config.log.directory = v;
    }
    if let Some(v) = env_var_non_empty("LOG_FILE_NAME") {
        config.log.file_name = v;
    }
    if let Some(v) = env_var_non_empty("LOG_ROLLING") {
        config.log.rolling = v;
    }
    if let Some(v) = env_var_non_empty("LOG_FORMAT") {
        config.log.format = v;
    }

    if config.tls.is_none()
        && let (Some(cert), Some(key)) =
            (env_var_non_empty("TLS_CERT"), env_var_non_empty("TLS_KEY"))
    {
        config.tls = Some(TlsConfig { cert, key });
    }

    if config.db.url.is_empty() {
        eprintln!("DATABASE_URL is not set");
        std::process::exit(1);
    }
    if config.jwt.secret.is_empty() {
        eprintln!("JWT_SECRET is not set");
        std::process::exit(1);
    }

    crate::config::CONFIG
        .set(config)
        .expect("config should be set");
}

pub fn get() -> &'static ServerConfig {
    CONFIG.get().expect("config should be set")
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct ServerConfig {
    #[serde(default = "default_listen_addr")]
    pub listen_addr: String,

    #[serde(default)]
    pub db: DbConfig,
    #[serde(default)]
    pub log: LogConfig,
    #[serde(default)]
    pub jwt: JwtConfig,
    #[serde(default)]
    pub tls: Option<TlsConfig>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            listen_addr: default_listen_addr(),
            db: DbConfig::default(),
            log: LogConfig::default(),
            jwt: JwtConfig::default(),
            tls: None,
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct JwtConfig {
    #[serde(default)]
    pub secret: String,
    #[serde(default = "default_jwt_expiry")]
    pub expiry: i64,
}

impl Default for JwtConfig {
    fn default() -> Self {
        Self {
            secret: String::new(),
            expiry: default_jwt_expiry(),
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct TlsConfig {
    pub cert: String,
    pub key: String,
}

#[allow(dead_code)]
pub fn default_false() -> bool {
    false
}
#[allow(dead_code)]
pub fn default_true() -> bool {
    true
}

fn default_listen_addr() -> String {
    "127.0.0.1:8008".into()
}

fn default_jwt_expiry() -> i64 {
    3600
}
