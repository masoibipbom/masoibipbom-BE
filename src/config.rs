//! Cấu hình ứng dụng, đọc từ biến môi trường và được kiểm tra ngay khi khởi động.
//!
//! Danh sách biến và giá trị mặc định xem tại `.env.example`.

use std::{fmt, net::IpAddr, str::FromStr, time::Duration};

/// Lỗi cấu hình. Không bao giờ chứa giá trị của biến (tránh lộ secret ra log).
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("thiếu biến môi trường bắt buộc `{0}`")]
    Missing(&'static str),
    #[error("biến môi trường `{key}` không hợp lệ: {reason}")]
    Invalid { key: &'static str, reason: String },
}

/// Chuỗi bí mật: `Debug`/`Display` luôn bị che để không vô tình bị log.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Lấy giá trị thật. Chỉ gọi tại nơi thực sự cần dùng (ví dụ khi mở kết nối DB).
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}

/// Định dạng log đầu ra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    /// Dễ đọc cho người, dùng khi phát triển.
    Pretty,
    /// JSON từng dòng, dùng cho production / hệ thống gom log.
    Json,
}

impl FromStr for LogFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "pretty" => Ok(Self::Pretty),
            "json" => Ok(Self::Json),
            _ => Err("chỉ chấp nhận `pretty` hoặc `json`".to_owned()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub host: IpAddr,
    pub port: u16,
    pub log_format: LogFormat,
    pub database: DatabaseConfig,
    pub http: HttpConfig,
}

#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub url: Secret,
    pub max_connections: u32,
    /// Thời gian tối đa chờ lấy một connection từ pool.
    pub acquire_timeout: Duration,
    /// Tự chạy migration khi khởi động. Mặc định tắt; bật có chủ đích theo môi trường.
    pub run_migrations: bool,
}

#[derive(Debug, Clone)]
pub struct HttpConfig {
    /// Thời gian tối đa xử lý một request trước khi trả 408.
    pub request_timeout: Duration,
    /// Kích thước body tối đa (byte).
    pub body_limit_bytes: usize,
    /// Origin được phép gọi API từ trình duyệt. Rỗng = không cho phép cross-origin.
    pub cors_allowed_origins: Vec<String>,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            request_timeout: Duration::from_secs(15),
            body_limit_bytes: 64 * 1024,
            cors_allowed_origins: Vec::new(),
        }
    }
}

impl Config {
    /// Đọc cấu hình từ biến môi trường của tiến trình.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Đọc cấu hình từ một hàm tra cứu bất kỳ — giúp test không phải sửa env toàn cục.
    pub fn from_lookup<F>(lookup: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let env = Env(lookup);
        let http_defaults = HttpConfig::default();

        let max_connections: u32 = env.parse_or("DATABASE_MAX_CONNECTIONS", 10)?;
        if max_connections == 0 {
            return Err(invalid("DATABASE_MAX_CONNECTIONS", "phải lớn hơn 0"));
        }

        Ok(Self {
            host: env.parse_or("APP_HOST", IpAddr::from([127, 0, 0, 1]))?,
            port: env.parse_or("APP_PORT", 8080)?,
            log_format: env.parse_or("LOG_FORMAT", LogFormat::Pretty)?,
            database: DatabaseConfig {
                url: Secret::new(env.required("DATABASE_URL")?),
                max_connections,
                acquire_timeout: env.secs_or("DATABASE_ACQUIRE_TIMEOUT_SECS", 5)?,
                run_migrations: env.parse_or("DATABASE_RUN_MIGRATIONS", false)?,
            },
            http: HttpConfig {
                request_timeout: env.secs_or(
                    "HTTP_REQUEST_TIMEOUT_SECS",
                    http_defaults.request_timeout.as_secs(),
                )?,
                body_limit_bytes: env
                    .parse_or("HTTP_BODY_LIMIT_BYTES", http_defaults.body_limit_bytes)?,
                cors_allowed_origins: env.origins("CORS_ALLOWED_ORIGINS")?,
            },
        })
    }

    pub fn socket_addr(&self) -> std::net::SocketAddr {
        (self.host, self.port).into()
    }
}

fn invalid(key: &'static str, reason: impl Into<String>) -> ConfigError {
    ConfigError::Invalid {
        key,
        reason: reason.into(),
    }
}

/// Bọc hàm tra cứu, coi giá trị rỗng/toàn khoảng trắng như không đặt.
struct Env<F>(F);

impl<F> Env<F>
where
    F: Fn(&str) -> Option<String>,
{
    fn get(&self, key: &str) -> Option<String> {
        (self.0)(key)
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
    }

    fn required(&self, key: &'static str) -> Result<String, ConfigError> {
        self.get(key).ok_or(ConfigError::Missing(key))
    }

    fn parse_or<T>(&self, key: &'static str, default: T) -> Result<T, ConfigError>
    where
        T: FromStr,
        T::Err: fmt::Display,
    {
        match self.get(key) {
            None => Ok(default),
            Some(raw) => raw.parse().map_err(|e: T::Err| invalid(key, e.to_string())),
        }
    }

    fn secs_or(&self, key: &'static str, default: u64) -> Result<Duration, ConfigError> {
        let secs: u64 = self.parse_or(key, default)?;
        if secs == 0 {
            return Err(invalid(key, "phải lớn hơn 0"));
        }
        Ok(Duration::from_secs(secs))
    }

    /// Danh sách origin, phân tách bằng dấu phẩy. Không chấp nhận `*` để tránh mở CORS tràn lan.
    fn origins(&self, key: &'static str) -> Result<Vec<String>, ConfigError> {
        let Some(raw) = self.get(key) else {
            return Ok(Vec::new());
        };
        raw.split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|origin| {
                let valid_scheme =
                    origin.starts_with("http://") || origin.starts_with("https://");
                if valid_scheme && !origin.ends_with('/') && origin.is_ascii() {
                    Ok(origin.to_owned())
                } else {
                    Err(invalid(
                        key,
                        "mỗi origin phải có dạng http(s)://host[:port], không có `/` cuối, không dùng `*`",
                    ))
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn config_from(pairs: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        Config::from_lookup(|k| map.get(k).cloned())
    }

    const DB: (&str, &str) = ("DATABASE_URL", "postgres://u:p@localhost/db");

    #[test]
    fn uses_defaults_when_only_required_vars_are_set() {
        let config = config_from(&[DB]).expect("config hợp lệ");

        assert_eq!(config.socket_addr().to_string(), "127.0.0.1:8080");
        assert_eq!(config.log_format, LogFormat::Pretty);
        assert_eq!(config.database.max_connections, 10);
        assert!(!config.database.run_migrations);
        assert_eq!(config.http.request_timeout, Duration::from_secs(15));
        assert!(config.http.cors_allowed_origins.is_empty());
    }

    #[test]
    fn missing_database_url_is_an_error() {
        assert_eq!(
            config_from(&[]).unwrap_err(),
            ConfigError::Missing("DATABASE_URL")
        );
        assert_eq!(
            config_from(&[("DATABASE_URL", "   ")]).unwrap_err(),
            ConfigError::Missing("DATABASE_URL")
        );
    }

    #[test]
    fn reads_overrides() {
        let config = config_from(&[
            DB,
            ("APP_HOST", "0.0.0.0"),
            ("APP_PORT", "3000"),
            ("LOG_FORMAT", "JSON"),
            ("DATABASE_RUN_MIGRATIONS", "true"),
            (
                "CORS_ALLOWED_ORIGINS",
                "http://localhost:5173, https://masoi.example",
            ),
        ])
        .expect("config hợp lệ");

        assert_eq!(config.socket_addr().to_string(), "0.0.0.0:3000");
        assert_eq!(config.log_format, LogFormat::Json);
        assert!(config.database.run_migrations);
        assert_eq!(
            config.http.cors_allowed_origins,
            ["http://localhost:5173", "https://masoi.example"]
        );
    }

    #[test]
    fn rejects_invalid_values() {
        for (key, value) in [
            ("APP_PORT", "not-a-port"),
            ("APP_PORT", "70000"),
            ("LOG_FORMAT", "xml"),
            ("DATABASE_MAX_CONNECTIONS", "0"),
            ("HTTP_REQUEST_TIMEOUT_SECS", "0"),
            ("CORS_ALLOWED_ORIGINS", "*"),
            ("CORS_ALLOWED_ORIGINS", "http://localhost:5173/"),
        ] {
            let err = config_from(&[DB, (key, value)]).unwrap_err();
            assert!(
                matches!(err, ConfigError::Invalid { key: k, .. } if k == key),
                "{key}={value} phải bị từ chối, nhận được {err:?}"
            );
        }
    }

    #[test]
    fn secret_is_redacted_in_debug_output() {
        let config = config_from(&[DB]).expect("config hợp lệ");
        let debug = format!("{config:?}");
        assert!(!debug.contains("u:p@"), "lộ DATABASE_URL: {debug}");
        assert!(debug.contains("Secret(***)"));
    }
}
