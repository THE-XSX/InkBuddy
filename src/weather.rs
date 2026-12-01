use crate::work_mode::WorkModeConfig;
use chrono::{DateTime, FixedOffset, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Write to a `.tmp` file then rename so sudden power loss never truncates config/cache files.
pub fn atomic_write(path: &str, data: impl AsRef<[u8]>) {
    let tmp = format!("{}.tmp", path);
    if fs::write(&tmp, data.as_ref()).is_ok() {
        if fs::rename(&tmp, path).is_ok() {
            return;
        }
        let _ = fs::remove_file(&tmp);
    }
    let _ = fs::write(path, data.as_ref());
}

pub const CONFIG_PATH: &str = "/mnt/onboard/.adds/alpine/weather_config.json";
pub const LOC_CACHE_PATH: &str = "/mnt/onboard/.adds/alpine/loc_cache.json";
pub const WEATHER_CACHE_PATH: &str = "/mnt/onboard/.adds/alpine/weather_cache.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LocMode {
    Auto,
    City,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AppConfig {
    #[serde(default)]
    pub mode: Option<LocMode>,
    #[serde(default)]
    pub city: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    #[serde(default = "default_refresh")]
    pub refresh_minutes: u64,
    #[serde(default)]
    pub work_mode: WorkModeConfig,
}

fn default_refresh() -> u64 {
    30
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            mode: Some(LocMode::Auto),
            city: String::new(),
            lat: None,
            lon: None,
            refresh_minutes: 30,
            work_mode: WorkModeConfig::default(),
        }
    }
}

impl AppConfig {
    pub fn effective_mode(&self) -> LocMode {
        if let Some(m) = self.mode {
            return m;
        }
        if !self.city.trim().is_empty() {
            LocMode::City
        } else {
            LocMode::Auto
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct LocCache {
    sig: String,
    city: String,
    lat: f64,
    lon: f64,
    ts: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct WeatherCache {
    data: WeatherData,
    ts: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WeatherData {
    pub current: CurrentWeather,
    pub hourly: HourlyWeather,
    pub daily: DailyWeather,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CurrentWeather {
    pub temperature_2m: f64,
    pub relative_humidity_2m: f64,
    pub apparent_temperature: f64,
    #[serde(default = "default_is_day")]
    pub is_day: i32,
    pub weather_code: i32,
    pub wind_speed_10m: f64,
}

fn default_is_day() -> i32 {
    1
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct HourlyWeather {
    pub time: Vec<String>,
    pub temperature_2m: Vec<f64>,
    pub precipitation_probability: Vec<Option<i32>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DailyWeather {
    pub time: Vec<String>,
    pub weather_code: Vec<i32>,
    pub temperature_2m_max: Vec<f64>,
    pub temperature_2m_min: Vec<f64>,
    pub precipitation_probability_max: Vec<Option<i32>>,
    pub sunrise: Vec<String>,
    pub sunset: Vec<String>,
    pub uv_index_max: Vec<f64>,
}

#[derive(Debug, Deserialize)]
struct IpSbResp {
    city: Option<String>,
    region: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct IpWhoResp {
    success: Option<bool>,
    city: Option<String>,
    region: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct IpApiResp {
    status: String,
    city: Option<String>,
    #[serde(rename = "regionName")]
    region_name: Option<String>,
    lat: Option<f64>,
    lon: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct GeoResp {
    results: Option<Vec<GeoItem>>,
}

#[derive(Debug, Deserialize)]
struct GeoItem {
    name: Option<String>,
    latitude: f64,
    longitude: f64,
    country: Option<String>,
    admin1: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CityCandidate {
    pub name: String,
    pub region: String,
    pub lat: f64,
    pub lon: f64,
}

pub const PRESET_CITIES: [(&str, f64, f64); 20] = [
    ("北京", 39.9075, 116.3972),
    ("上海", 31.2222, 121.4581),
    ("广州", 23.1317, 113.2660),
    ("深圳", 22.5455, 114.0683),
    ("杭州", 30.2937, 120.1614),
    ("成都", 30.6667, 104.0667),
    ("南京", 32.0617, 118.7778),
    ("武汉", 30.5833, 114.2667),
    ("西安", 34.2583, 108.9286),
    ("重庆", 29.5628, 106.5528),
    ("苏州", 31.3041, 120.5954),
    ("天津", 39.1422, 117.1767),
    ("长沙", 28.1987, 112.9709),
    ("青岛", 36.0649, 120.3804),
    ("厦门", 24.4798, 118.0819),
    ("昆明", 25.0389, 102.7183),
    ("哈尔滨", 45.7500, 126.6500),
    ("沈阳", 41.7922, 123.4328),
    ("香港", 22.2783, 114.1747),
    ("台北", 25.0478, 121.5319),
];

pub fn now_cn() -> DateTime<FixedOffset> {
    let tz = FixedOffset::east_opt(8 * 3600).unwrap();
    Utc::now().with_timezone(&tz)
}

fn epoch_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

pub fn build_agent() -> ureq::Agent {
    let _ = rustls::crypto::CryptoProvider::install_default(rustls_rustcrypto::provider());
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        .root_certs(ureq::tls::RootCerts::WebPki)
        .build();
    let cfg = ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_connect(Some(Duration::from_secs(3)))
        .timeout_global(Some(Duration::from_secs(6)))
        .user_agent("InkBuddy/1.0")
        .build();
    ureq::Agent::new_with_config(cfg)
}

pub fn read_config() -> AppConfig {
    if let Ok(raw) = fs::read_to_string(CONFIG_PATH) {
        if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {
            if cfg.refresh_minutes < 1 {
                cfg.refresh_minutes = 30;
            }
            cfg.work_mode.sanitize();
            return cfg;
        }
    }
    AppConfig::default()
}

pub fn save_config(cfg: &AppConfig) {
    if let Ok(s) = serde_json::to_string_pretty(cfg) {
        atomic_write(CONFIG_PATH, s);
    }
}

pub fn write_loc_cache(cfg: &AppConfig, city: &str, lat: f64, lon: f64) {
    let cache = LocCache {
        sig: config_sig(cfg),
        city: city.to_string(),
        lat,
        lon,
        ts: epoch_secs(),
    };
    if let Ok(s) = serde_json::to_string(&cache) {
        atomic_write(LOC_CACHE_PATH, s);
    }
}

pub fn clear_loc_cache() {
    let _ = fs::remove_file(LOC_CACHE_PATH);
}

fn config_sig(cfg: &AppConfig) -> String {
    format!("v2:{:?}:{}:{:?}:{:?}", cfg.effective_mode(), cfg.city, cfg.lat, cfg.lon)
}

const CHINA_CITIES_TSV: &str = include_str!("china_cities.tsv");

struct CityRow {
    is_major: bool,
    zh: &'static str,
    region: &'static str,
    lat: f64,
    lon: f64,
    keys: &'static str,
    primary_key_len: usize,
}

static CHINA_CITY_INDEX: OnceLock<Vec<CityRow>> = OnceLock::new();

fn china_city_index() -> &'static [CityRow] {
    CHINA_CITY_INDEX
        .get_or_init(|| {
            let mut rows = Vec::with_capacity(3200);
            for line in CHINA_CITIES_TSV.lines() {
                let mut cols = line.split('\t');
                let (Some(major_s), Some(zh), Some(region), Some(lat_s), Some(lon_s), Some(keys)) = (
                    cols.next(),
                    cols.next(),
                    cols.next(),
                    cols.next(),
                    cols.next(),
                    cols.next(),
                ) else {
                    continue;
                };
                if let (Ok(lat), Ok(lon)) = (lat_s.parse::<f64>(), lon_s.parse::<f64>()) {
                    let primary_key_len = keys.split('|').next().map_or(0, |k| k.len());
                    rows.push(CityRow {
                        is_major: major_s == "1",
                        zh,
                        region,
                        lat,
                        lon,
                        keys,
                        primary_key_len,
                    });
                }
            }
            rows
        })
        .as_slice()
}

fn search_local_china_cities(query: &str) -> Vec<(u8, CityCandidate)> {
    let q_trim = query.trim();
    if q_trim.is_empty() {
        return Vec::new();
    }
    let q_is_ascii = q_trim.is_ascii();
    let q_norm: String = q_trim
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();

    let mut scored: Vec<(u8, usize, &'static CityRow)> = Vec::with_capacity(64);
    for row in china_city_index() {
        let rank: Option<u8> = if !q_is_ascii && row.zh == q_trim {
            Some(if row.is_major { 0 } else { 1 })
        } else if !q_is_ascii && row.zh.contains(q_trim) {
            Some(if row.is_major { 2 } else { 3 })
        } else if !q_norm.is_empty() {
            let mut best: Option<u8> = None;
            for k in row.keys.split('|') {
                let r = if k == q_norm {
                    Some(if row.is_major { 0 } else { 1 })
                } else if k.starts_with(&q_norm) {
                    Some(if row.is_major { 2 } else { 3 })
                } else if q_norm.len() >= 3 && k.contains(&q_norm) {
                    Some(if row.is_major { 4 } else { 5 })
                } else {
                    None
                };
                if let Some(rv) = r {
                    best = Some(best.map_or(rv, |b| b.min(rv)));
                    if rv == 0 {
                        break;
                    }
                }
            }
            best
        } else {
            None
        };

        if let Some(r) = rank {
            scored.push((r, row.primary_key_len, row));
        }
    }

    scored.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.zh.cmp(b.2.zh)));
    scored.truncate(30);
    scored
        .into_iter()
        .map(|(r, _, row)| {
            (
                r,
                CityCandidate {
                    name: row.zh.to_string(),
                    region: row.region.to_string(),
                    lat: row.lat,
                    lon: row.lon,
                },
            )
        })
        .collect()
}

fn search_open_meteo(agent: &ureq::Agent, q: &str) -> Result<Vec<CityCandidate>, String> {
    let encoded = url_encode(q);
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=20&language=zh&format=json",
        encoded
    );
    let mut resp = agent.get(&url).call().map_err(|e| format!("搜索请求失败: {}", e))?;
    let geo: GeoResp = resp.body_mut().read_json().map_err(|e| format!("解析失败: {}", e))?;
    let items = geo.results.unwrap_or_default();
    Ok(items
        .into_iter()
        .map(|it| {
            let name = it.name.unwrap_or_else(|| q.to_string());
            let mut parts = Vec::new();
            if let Some(a) = it.admin1.filter(|s| !s.is_empty()) {
                parts.push(a);
            }
            if let Some(c) = it.country.filter(|s| !s.is_empty()) {
                parts.push(c);
            }
            CityCandidate {
                name,
                region: parts.join(", "),
                lat: it.latitude,
                lon: it.longitude,
            }
        })
        .collect())
}

pub fn search_cities(agent: &ureq::Agent, query: &str) -> Result<Vec<CityCandidate>, String> {
    let q = query.trim();
    if q.is_empty() {
        return Err("请输入城市拼音或英文名".to_string());
    }

    let local_scored = search_local_china_cities(q);
    let has_strong_local = local_scored.iter().any(|(r, _)| *r <= 3) && local_scored.len() >= 5;
    let has_exact_local = local_scored.iter().any(|(r, _)| *r <= 1);
    let mut results: Vec<CityCandidate> = local_scored.into_iter().map(|(_, c)| c).collect();

    // Fast path for strong domestic matches; otherwise also query Open-Meteo for global/unlisted places
    if has_strong_local || (has_exact_local && results.len() >= 1 && q.len() >= 5) {
        return Ok(results);
    }

    match search_open_meteo(agent, q) {
        Ok(remote) => {
            for cand in remote {
                let dup = results.iter().any(|r| {
                    (r.lat - cand.lat).abs() < 0.12 && (r.lon - cand.lon).abs() < 0.12
                });
                if !dup {
                    results.push(cand);
                }
            }
            if results.is_empty() {
                Err(format!("未找到 \"{}\"，请检查拼写", q))
            } else {
                Ok(results)
            }
        }
        Err(e) => {
            if results.is_empty() {
                Err(e)
            } else {
                Ok(results)
            }
        }
    }
}

fn localize_city_name(agent: &ureq::Agent, raw_city: &str) -> String {
    let trimmed = raw_city.trim();
    if trimmed.is_ascii() && !trimmed.is_empty() {
        let local = search_local_china_cities(trimmed);
        if let Some((rank, cand)) = local.into_iter().next() {
            if rank <= 1 {
                return cand.name;
            }
        }
        if let Ok(list) = search_open_meteo(agent, trimmed) {
            if let Some(first) = list.into_iter().next() {
                return first.name;
            }
        }
    }
    raw_city.to_string()
}

pub fn fetch_ip_location(agent: &ureq::Agent) -> Result<(String, f64, f64), String> {
    // Primary: api.ip.sb (accurate Chinese prefecture-level city e.g. Foshan)
    if let Ok(mut resp) = agent.get("https://api.ip.sb/geoip").call() {
        if let Ok(sb) = resp.body_mut().read_json::<IpSbResp>() {
            if let (Some(lat), Some(lon)) = (sb.latitude, sb.longitude) {
                let raw_city = sb
                    .city
                    .filter(|s| !s.is_empty())
                    .or(sb.region)
                    .unwrap_or_else(|| "本地".to_string());
                let city = localize_city_name(agent, &raw_city);
                return Ok((city, lat, lon));
            }
        }
    }

    // Fallback 1: ipwho.is
    if let Ok(mut resp) = agent.get("https://ipwho.is/?lang=zh-CN").call() {
        if let Ok(w) = resp.body_mut().read_json::<IpWhoResp>() {
            if w.success.unwrap_or(false) {
                if let (Some(lat), Some(lon)) = (w.latitude, w.longitude) {
                    let city = w
                        .city
                        .filter(|s| !s.is_empty())
                        .or(w.region)
                        .unwrap_or_else(|| "本地".to_string());
                    return Ok((city, lat, lon));
                }
            }
        }
    }

    // Fallback 2: ip-api.com
    let url = "http://ip-api.com/json/?lang=zh-CN&fields=status,city,regionName,lat,lon";
    let mut resp = agent.get(url).call().map_err(|e| format!("IP定位请求失败: {}", e))?;
    let ip: IpApiResp = resp.body_mut().read_json().map_err(|e| format!("IP定位解析失败: {}", e))?;
    if ip.status == "success" {
        if let (Some(lat), Some(lon)) = (ip.lat, ip.lon) {
            let city = ip
                .city
                .filter(|s| !s.is_empty())
                .or(ip.region_name)
                .unwrap_or_else(|| "本地".to_string());
            return Ok((city, lat, lon));
        }
    }
    Err("IP定位返回无效数据".to_string())
}

pub fn resolve_location(agent: &ureq::Agent, cfg: &AppConfig) -> (String, f64, f64) {
    let sig = config_sig(cfg);
    if let Ok(raw) = fs::read_to_string(LOC_CACHE_PATH) {
        if let Ok(c) = serde_json::from_str::<LocCache>(&raw) {
            if c.sig == sig && (epoch_secs() - c.ts) < 21600.0 {
                return (c.city, c.lat, c.lon);
            }
        }
    }

    let mut found: Option<(String, f64, f64)> = None;
    if cfg.effective_mode() == LocMode::City && !cfg.city.trim().is_empty() {
        for &(cname, clat, clon) in &PRESET_CITIES {
            if cname == cfg.city.trim() {
                found = Some((cname.to_string(), clat, clon));
                break;
            }
        }
        if found.is_none() {
            if let Ok(list) = search_cities(agent, &cfg.city) {
                if let Some(first) = list.into_iter().next() {
                    found = Some((first.name, first.lat, first.lon));
                }
            }
        }
    }

    if found.is_none() {
        if let Ok(ip_loc) = fetch_ip_location(agent) {
            found = Some(ip_loc);
        }
    }

    if let Some((city, lat, lon)) = found {
        write_loc_cache(cfg, &city, lat, lon);
        return (city, lat, lon);
    }

    if let Ok(raw) = fs::read_to_string(LOC_CACHE_PATH) {
        if let Ok(c) = serde_json::from_str::<LocCache>(&raw) {
            return (c.city, c.lat, c.lon);
        }
    }

    ("广州".to_string(), 23.1317, 113.266)
}

pub fn fetch_weather(agent: &ureq::Agent, lat: f64, lon: f64) -> Result<WeatherData, String> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}\
         &current=temperature_2m,relative_humidity_2m,apparent_temperature,is_day,weather_code,wind_speed_10m\
         &hourly=temperature_2m,precipitation_probability\
         &daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,sunrise,sunset,uv_index_max\
         &timezone=Asia%2FShanghai&forecast_days=5",
        lat, lon
    );

    let mut last_err = String::from("请求失败");
    for _ in 0..2 {
        match agent.get(&url).call() {
            Ok(mut resp) => match resp.body_mut().read_json::<WeatherData>() {
                Ok(data) => {
                    let cache = WeatherCache {
                        data: data.clone(),
                        ts: epoch_secs(),
                    };
                    if let Ok(s) = serde_json::to_string(&cache) {
                        atomic_write(WEATHER_CACHE_PATH, s);
                    }
                    return Ok(data);
                }
                Err(e) => last_err = format!("JSON解析失败: {}", e),
            },
            Err(e) => last_err = format!("网络错误: {}", e),
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Err(last_err)
}

pub fn load_cached_weather() -> Option<WeatherData> {
    let raw = fs::read_to_string(WEATHER_CACHE_PATH).ok()?;
    if let Ok(wc) = serde_json::from_str::<WeatherCache>(&raw) {
        return Some(wc.data);
    }
    serde_json::from_str::<WeatherData>(&raw).ok()
}

#[derive(Debug, Clone)]
pub struct BatteryInfo {
    pub percent: Option<u8>,
    pub charging: bool,
    pub label: String,
}

fn battery_supply_dir() -> Option<&'static Path> {
    static BAT_DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    BAT_DIR
        .get_or_init(|| {
            let entries = fs::read_dir("/sys/class/power_supply").ok()?;
            for entry in entries.flatten() {
                let dir = entry.path();
                if dir.join("capacity").exists() {
                    return Some(dir);
                }
            }
            None
        })
        .as_deref()
}

pub fn read_battery_info() -> BatteryInfo {
    let Some(dir) = battery_supply_dir() else {
        return BatteryInfo {
            percent: None,
            charging: false,
            label: "--%".to_string(),
        };
    };
    if let Ok(cap) = fs::read_to_string(dir.join("capacity")) {
        let cap = cap.trim();
        let pct = cap.parse::<u8>().ok().map(|v| v.min(100));
        let charging = fs::read_to_string(dir.join("status"))
            .map(|s| s.trim().eq_ignore_ascii_case("charging"))
            .unwrap_or(false);
        let label = if charging {
            format!("{}%+", cap)
        } else {
            format!("{}%", cap)
        };
        return BatteryInfo {
            percent: pct,
            charging,
            label,
        };
    }
    BatteryInfo {
        percent: None,
        charging: false,
        label: "--%".to_string(),
    }
}

pub fn wmo_desc(code: i32) -> &'static str {
    match code {
        0 => "晴朗",
        1 => "大部晴朗",
        2 => "局部多云",
        3 => "阴天",
        45 => "有雾",
        48 => "冻雾",
        51 => "毛毛雨",
        53 => "小阵雨",
        55 => "密集细雨",
        56 => "冻毛毛雨",
        57 => "冻雨",
        61 => "小雨",
        63 => "中雨",
        65 => "大雨",
        66 => "小冻雨",
        67 => "大冻雨",
        71 => "小雪",
        73 => "中雪",
        75 => "大雪",
        77 => "雪粒",
        80 => "阵雨",
        81 => "中阵雨",
        82 => "强阵雨",
        85 => "小阵雪",
        86 => "大阵雪",
        95 => "雷阵雨",
        96 => "雷雨冰雹",
        99 => "强雷雨冰雹",
        _ => "多云",
    }
}

fn url_encode(s: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(s.len() * 3);
    for &b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push('%');
                out.push(HEX[(b >> 4) as usize] as char);
                out.push(HEX[(b & 0x0F) as usize] as char);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_local_china_county_search() {
        let res = search_local_china_cities("Sixian");
        assert!(!res.is_empty());
        assert_eq!(res[0].1.name, "泗县");
        assert!(res[0].1.region.contains("安徽"));

        let res_sp = search_local_china_cities("Si xian");
        assert_eq!(res_sp[0].1.name, "泗县");

        let res_zh = search_local_china_cities("泗县");
        assert_eq!(res_zh[0].1.name, "泗县");

        let res_fy = search_local_china_cities("Fengyang");
        assert_eq!(res_fy[0].1.name, "凤阳");

        let res_cheng = search_local_china_cities("Cheng");
        assert!(res_cheng.iter().take(5).any(|(_, c)| c.name == "成都"));
        assert!(res_cheng.iter().any(|(_, c)| c.name == "承德"));

        let res_xian = search_local_china_cities("Xian");
        assert_eq!(res_xian[0].1.name, "西安");
    }
}
