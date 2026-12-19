// The catalog of Soplos applications, which of them fit this system and what
// apt says about them. Nothing here asks for a password; installing and
// removing go through privileged.rs.

use std::collections::HashMap;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

/// The same file the window shows: its packages are the only ones this program
/// installs, removes or opens.
const CATALOG: &str = include_str!("../../../src/lib/catalog.json");

const LOADER_INFO: &str = "/sys/firmware/efi/efivars/LoaderInfo-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f";

#[derive(Deserialize)]
pub struct App {
    pub id: String,
    pub package: String,
}

pub fn catalog() -> &'static [App] {
    static APPS: OnceLock<Vec<App>> = OnceLock::new();
    APPS.get_or_init(|| serde_json::from_str(CATALOG).expect("catalog.json is valid"))
}

pub fn app(id: &str) -> Result<&'static App, String> {
    catalog().iter().find(|app| app.id == id).ok_or_else(|| format!("Not a Soplos application: {id}"))
}

#[derive(Serialize)]
pub struct System {
    desktop: &'static str,
    bootloader: &'static str,
    live: bool,
}

pub fn desktop_of(current: &str) -> &'static str {
    let current = current.to_lowercase();
    if current.contains("gnome") {
        "gnome"
    } else if current.contains("kde") || current.contains("plasma") {
        "kde"
    } else if current.contains("xfce") {
        "xfce"
    } else if current.contains("sway") {
        "sway"
    } else {
        "other"
    }
}

/// `loader_info` is what the loader of this start left in the firmware; it is
/// empty with GRUB.
pub fn bootloader_of(limine_soplos: bool, loader_info: &str) -> &'static str {
    if loader_info.starts_with("systemd-boot") {
        "systemd-boot"
    } else if loader_info.starts_with("Limine") || limine_soplos {
        "limine"
    } else {
        "grub"
    }
}

#[tauri::command]
pub fn get_system() -> System {
    // The variable is UTF-16 after four bytes of attributes.
    let info = std::fs::read(LOADER_INFO).unwrap_or_default();
    let info: String = info.iter().skip(4).filter(|b| **b != 0).map(|b| *b as char).collect();
    let cmdline = std::fs::read_to_string("/proc/cmdline").unwrap_or_default();
    System {
        desktop: desktop_of(&std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default()),
        bootloader: bootloader_of(Path::new("/etc/limine-soplos/install.conf").exists(), &info),
        live: Path::new("/run/live").is_dir() || cmdline.contains("boot=live"),
    }
}

#[derive(Serialize, Default, Clone)]
pub struct Status {
    /// The installed version, empty when it is not installed.
    installed: String,
    /// The version apt would install, empty when no repository has it.
    candidate: String,
}

/// The output of `apt-cache policy`, run in English.
pub fn parse_policy(text: &str) -> HashMap<String, Status> {
    let mut found: HashMap<String, Status> = HashMap::new();
    let mut package = String::new();
    for line in text.lines() {
        if let Some(name) = line.strip_suffix(':').filter(|_| !line.starts_with(' ')) {
            package = name.to_string();
            found.insert(package.clone(), Status::default());
        } else if let Some(status) = found.get_mut(&package) {
            let value = |v: &str| if v == "(none)" { String::new() } else { v.to_string() };
            if let Some(v) = line.strip_prefix("  Installed: ") {
                status.installed = value(v);
            } else if let Some(v) = line.strip_prefix("  Candidate: ") {
                status.candidate = value(v);
            }
        }
    }
    found
}

#[tauri::command]
pub async fn get_status() -> HashMap<String, Status> {
    let output = Command::new("apt-cache")
        .arg("policy")
        .args(catalog().iter().map(|a| a.package.as_str()))
        .env("LC_ALL", "C")
        .output();
    output.map(|o| parse_policy(&String::from_utf8_lossy(&o.stdout))).unwrap_or_default()
}

#[tauri::command]
pub fn open_app(id: String) -> Result<(), String> {
    let program = Path::new("/usr/bin").join(&app(&id)?.package);
    let mut child = Command::new(program).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| e.to_string())?;
    // Waited for apart, so no defunct process is left when it is closed.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalog_has_each_app_once() {
        let mut ids: Vec<&str> = catalog().iter().map(|a| a.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 22);
        assert!(catalog().iter().all(|a| a.package.starts_with("soplos-")));
        assert!(app("store").is_ok() && app("terminal").is_ok() && app("sway-ricing").is_ok() && app("bash").is_err());
    }

    #[test]
    fn the_system_is_told_apart() {
        assert_eq!(desktop_of("XFCE"), "xfce");
        assert_eq!(desktop_of("KDE"), "kde");
        assert_eq!(desktop_of("GNOME"), "gnome");
        assert_eq!(desktop_of("sway"), "sway");
        assert_eq!(bootloader_of(false, ""), "grub");
        assert_eq!(bootloader_of(true, ""), "limine");
        assert_eq!(bootloader_of(true, "systemd-boot 262"), "systemd-boot");
    }

    #[test]
    fn the_policy_of_apt_is_read() {
        let text = "soplos-store:\n  Installed: 3.0.0-1\n  Candidate: 3.0.0-1\n  Version table:\n     3.0.0 500\nsoplos-panel:\n  Installed: (none)\n  Candidate: (none)\n";
        let found = parse_policy(text);
        assert_eq!(found["soplos-store"].installed, "3.0.0-1");
        assert!(found["soplos-panel"].candidate.is_empty());
    }
}
