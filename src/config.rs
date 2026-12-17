//! Konfigurasi aplikasi kiosk.
//!
//! Urutan prioritas, tertinggi lebih dulu:
//!   1. Variabel lingkungan (KIOSK_BASE_URL, KIOSK_API_KEY, ...)
//!   2. `config/kiosk.json` (atau `kiosk.json`) di samping executable
//!   3. `assets/kiosk.json` (nilai bawaan saat dibangun)

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

use log::warn;
use serde_json::Value;

const DEFAULT_JSON: &str = include_str!("../assets/kiosk.json");

#[derive(Debug, Clone)]
pub struct AppConfig {
    /// URL dasar server Laravel, tanpa garis miring di akhir.
    pub base_url: String,
    /// API key bersama (`X-Kiosk-Api-Key`).
    pub api_key: String,
    /// Device token opsional (`X-Kiosk-Device-Token`).
    pub device_token: Option<String>,
    pub device_name: String,
    pub idle_timeout_seconds: u64,
    pub kiosk_mode: bool,
    pub enable_webcam_scanner: bool,
    pub request_timeout_seconds: u64,
}

impl AppConfig {
    pub fn has_api_key(&self) -> bool {
        !self.api_key.trim().is_empty()
    }

    pub fn has_device_token(&self) -> bool {
        self.device_token
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
    }

    fn from_map(map: &HashMap<String, Value>) -> Self {
        fn str_value(map: &HashMap<String, Value>, key: &str, fallback: &str) -> String {
            map.get(key)
                .map(|value| match value {
                    Value::Null => fallback.to_string(),
                    Value::String(text) => text.clone(),
                    other => other.to_string(),
                })
                .unwrap_or_else(|| fallback.to_string())
        }

        fn int_value(map: &HashMap<String, Value>, key: &str, fallback: i64) -> i64 {
            match map.get(key) {
                Some(Value::Number(number)) => number
                    .as_i64()
                    .or_else(|| number.as_f64().map(|n| n as i64))
                    .unwrap_or(fallback),
                Some(Value::String(text)) => text.trim().parse().unwrap_or(fallback),
                _ => fallback,
            }
        }

        fn bool_value(map: &HashMap<String, Value>, key: &str, fallback: bool) -> bool {
            match map.get(key) {
                Some(Value::Bool(value)) => *value,
                Some(Value::String(text)) => match text.trim().to_ascii_lowercase().as_str() {
                    "true" | "1" => true,
                    "false" | "0" => false,
                    _ => fallback,
                },
                Some(Value::Number(number)) => number.as_i64().unwrap_or(0) != 0,
                _ => fallback,
            }
        }

        fn normalized_base_url(raw: &str) -> String {
            let mut value = raw.trim().to_string();
            if value.is_empty() {
                return "http://localhost:8000".to_string();
            }
            while value.ends_with('/') {
                value.pop();
            }
            value
        }

        let device_token = str_value(map, "deviceToken", "").trim().to_string();

        Self {
            base_url: normalized_base_url(&str_value(map, "baseUrl", "http://localhost:8000")),
            api_key: str_value(map, "apiKey", "").trim().to_string(),
            device_token: if device_token.is_empty() {
                None
            } else {
                Some(device_token)
            },
            device_name: str_value(map, "deviceName", "Kiosk Ruang Baca")
                .trim()
                .to_string(),
            idle_timeout_seconds: int_value(map, "idleTimeoutSeconds", 90).clamp(15, 3600) as u64,
            kiosk_mode: bool_value(map, "kioskMode", true),
            enable_webcam_scanner: bool_value(map, "enableWebcamScanner", true),
            request_timeout_seconds: int_value(map, "requestTimeoutSeconds", 25).clamp(5, 120)
                as u64,
        }
    }

    fn parse_json(raw: &str) -> Option<HashMap<String, Value>> {
        serde_json::from_str::<Value>(raw)
            .ok()
            .and_then(|value| match value {
                Value::Object(map) => Some(
                    map.into_iter()
                        .map(|(key, value)| (key, value))
                        .collect::<HashMap<_, _>>(),
                ),
                _ => None,
            })
    }

    /// Lokasi berkas konfigurasi eksternal (untuk ditampilkan ke teknisi).
    pub fn external_config_path() -> PathBuf {
        let exe_dir = env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."));
        exe_dir.join("config").join("kiosk.json")
    }

    pub fn load() -> Self {
        let mut env_map = HashMap::new();
        for (env_key, config_key) in [
            ("KIOSK_BASE_URL", "baseUrl"),
            ("KIOSK_API_KEY", "apiKey"),
            ("KIOSK_DEVICE_TOKEN", "deviceToken"),
            ("KIOSK_DEVICE_NAME", "deviceName"),
        ] {
            if let Ok(value) = env::var(env_key) {
                if !value.trim().is_empty() {
                    env_map.insert(config_key.to_string(), Value::String(value));
                }
            }
        }

        let mut merged = Self::parse_json(DEFAULT_JSON).unwrap_or_default();
        if let Some(file_map) = Self::read_external_config() {
            merged.extend(file_map);
        }
        merged.extend(env_map);

        Self::from_map(&merged)
    }

    fn read_external_config() -> Option<HashMap<String, Value>> {
        let exe_dir = env::current_exe()
            .ok()?
            .parent()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));

        let candidates = [
            exe_dir.join("config").join("kiosk.json"),
            exe_dir.join("kiosk.json"),
        ];

        for candidate in candidates {
            if candidate.is_file() {
                match fs::read_to_string(&candidate) {
                    Ok(raw) => {
                        if let Some(map) = Self::parse_json(&raw) {
                            return Some(map);
                        }
                        warn!(
                            "Konfigurasi {} tidak valid, diabaikan.",
                            candidate.display()
                        );
                    }
                    Err(error) => {
                        warn!("Gagal membaca {}: {error}", candidate.display());
                    }
                }
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::AppConfig;
    use serde_json::json;
    use std::collections::HashMap;

    fn map(value: serde_json::Value) -> HashMap<String, serde_json::Value> {
        match value {
            serde_json::Value::Object(map) => map.into_iter().collect(),
            _ => HashMap::new(),
        }
    }

    #[test]
    fn parses_defaults_and_normalizes_url() {
        let config = AppConfig::from_map(&map(json!({
            "baseUrl": "https://example.com///",
            "apiKey": "  rbk_test  ",
        })));
        assert_eq!(config.base_url, "https://example.com");
        assert_eq!(config.api_key, "rbk_test");
        assert!(config.has_api_key());
        assert!(!config.has_device_token());
        assert_eq!(config.idle_timeout_seconds, 90);
        assert!(config.kiosk_mode);
    }

    #[test]
    fn clamps_numeric_values() {
        let config = AppConfig::from_map(&map(json!({
            "idleTimeoutSeconds": 1,
            "requestTimeoutSeconds": 999,
        })));
        assert_eq!(config.idle_timeout_seconds, 15);
        assert_eq!(config.request_timeout_seconds, 120);
    }

    #[test]
    fn accepts_string_booleans() {
        let config = AppConfig::from_map(&map(json!({
            "kioskMode": "false",
            "enableWebcamScanner": "0",
        })));
        assert!(!config.kiosk_mode);
        assert!(!config.enable_webcam_scanner);
    }
}
