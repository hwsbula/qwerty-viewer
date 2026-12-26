use serde::{Deserialize, Serialize};
use std::path::PathBuf;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    #[default]
    Automatic,
    Light,
    Dark,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Camera {
    pub id: String,
    pub name: String,
    pub location: String,
}
#[derive(Default, Serialize, Deserialize)]
pub struct Settings {
    pub cameras: Vec<Camera>,
    pub columns: usize,
    #[serde(default)]
    pub appearance: Appearance,
}
// Keep the original settings and Keychain identities across the app rename.
// This preserves camera connections, saved layout, and appearance preferences.
pub fn data_path() -> PathBuf {
    if let Some(dir) = std::env::var_os("LUMA_DATA_DIR") {
        return PathBuf::from(dir).join("cameras.json");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join("Library/Application Support/Luma/cameras.json");
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/cameras.json")
}
pub fn load() -> Settings {
    std::fs::read(data_path())
        .ok()
        .and_then(|d| serde_json::from_slice(&d).ok())
        .unwrap_or_default()
}
pub fn save(settings: &Settings) -> Result<(), String> {
    let p = data_path();
    std::fs::create_dir_all(p.parent().unwrap())
        .map_err(|_| "Couldn't create the camera settings folder.")?;
    let bytes =
        serde_json::to_vec_pretty(settings).map_err(|_| "Couldn't save camera settings.")?;
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, bytes).map_err(|_| "Couldn't write camera settings.")?;
    std::fs::rename(tmp, p).map_err(|_| "Couldn't finish saving camera settings.".into())
}
#[cfg(target_os = "macos")]
pub fn secret_save(id: &str, address: &str) -> Result<(), String> {
    security_framework::passwords::set_generic_password(
        "com.luma.monitor.stream",
        id,
        address.as_bytes(),
    )
    .map_err(|_| "Keychain couldn't save this address. Allow access and try again.".into())
}
#[cfg(target_os = "macos")]
pub fn secret_load(id: &str) -> Option<String> {
    security_framework::passwords::get_generic_password("com.luma.monitor.stream", id)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
}
#[cfg(target_os = "macos")]
pub fn secret_delete(id: &str) {
    let _ = security_framework::passwords::delete_generic_password("com.luma.monitor.stream", id);
}
#[cfg(not(target_os = "macos"))]
pub fn secret_save(_: &str, _: &str) -> Result<(), String> {
    Err("Persistent connections are supported on macOS in this version.".into())
}
#[cfg(not(target_os = "macos"))]
pub fn secret_load(_: &str) -> Option<String> {
    None
}
#[cfg(not(target_os = "macos"))]
pub fn secret_delete(_: &str) {}
pub fn validate_address(address: &str) -> Result<String, String> {
    let parsed = url::Url::parse(address.trim())
        .map_err(|_| "Enter the full stream address, beginning with rtsp:// or https://.")?;
    if !matches!(parsed.scheme(), "rtsp" | "rtsps" | "http" | "https")
        || parsed.host_str().is_none()
    {
        return Err("Use an RTSP, RTSPS, HTTP or HTTPS camera stream address.".into());
    }
    Ok(parsed.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn existing_camera_settings_gain_automatic_appearance_and_keep_saved_choices() {
        let existing = r#"{"cameras":[{"id":"sample","name":"Front entrance","location":"Outside"}],"columns":3}"#;
        let mut settings: Settings = serde_json::from_str(existing).unwrap();
        assert_eq!(settings.appearance, Appearance::Automatic);
        for choice in [Appearance::Light, Appearance::Dark, Appearance::Automatic] {
            settings.appearance = choice;
            let saved = serde_json::to_vec_pretty(&settings).unwrap();
            let restored: Settings = serde_json::from_slice(&saved).unwrap();
            assert_eq!(restored.appearance, choice);
            assert_eq!(restored.columns, 3);
            assert_eq!(restored.cameras[0].id, "sample");
            assert_eq!(restored.cameras[0].name, "Front entrance");
        }
    }

    #[test]
    fn validates_camera_addresses() {
        assert!(validate_address("rtsp://user:password@192.168.1.20:554/stream1").is_ok());
        assert!(validate_address("https://example.com/live.m3u8?token=sample").is_ok());
        for s in [
            "",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "https://",
            "camera.local",
        ] {
            assert!(validate_address(s).is_err(), "{s}");
        }
    }
}
