use crate::apps::Window;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Browser {
    #[default]
    Auto,
    Firefox,
    Chrome,
    Edge,
    Brave,
}
impl Browser {
    pub fn identify(app: &str) -> Option<Self> {
        match app.to_ascii_lowercase().trim_end_matches(".exe") {
            "firefox" | "firefox-esr" | "mozilla firefox" => Some(Self::Firefox),
            "chrome" | "google chrome" | "google-chrome" | "chromium" | "chromium-browser" => {
                Some(Self::Chrome)
            }
            "msedge" | "microsoft edge" | "microsoft-edge" => Some(Self::Edge),
            "brave" | "brave browser" | "brave-browser" => Some(Self::Brave),
            _ => None,
        }
    }
    pub fn candidates(self, windows: &[Window]) -> Vec<Self> {
        if self != Self::Auto {
            return vec![self];
        }
        let mut order = vec![];
        for b in windows
            .iter()
            .filter_map(|w| Self::identify(&w.app))
            .chain([Self::Firefox, Self::Chrome, Self::Edge, Self::Brave])
        {
            if !order.contains(&b) {
                order.push(b)
            }
        }
        order
    }
    pub fn launch(self, url: &str, windows: &[Window]) -> Result<(), String> {
        for browser in self.candidates(windows) {
            if launch_browser(browser, url) {
                return Ok(());
            }
        }
        Err(format!(
            "No usable {:?} browser found. Open YouTube in its own window or change the browser in Settings.",
            self
        ))
    }
}
#[cfg(windows)]
fn launch_browser(b: Browser, url: &str) -> bool {
    use std::{env, path::PathBuf, process::Command};
    let bins: &[&str] = match b {
        Browser::Firefox => &["Mozilla Firefox/firefox.exe"],
        Browser::Chrome => &[
            "Google/Chrome/Application/chrome.exe",
            "Chromium/Application/chrome.exe",
        ],
        Browser::Edge => &["Microsoft/Edge/Application/msedge.exe"],
        Browser::Brave => &["BraveSoftware/Brave-Browser/Application/brave.exe"],
        Browser::Auto => return false,
    };
    let flag = if b == Browser::Firefox {
        "-new-window"
    } else {
        "--new-window"
    };
    for base in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"]
        .into_iter()
        .filter_map(env::var_os)
    {
        for bin in bins {
            let path = PathBuf::from(&base).join(bin);
            if path.is_file() && Command::new(path).args([flag, url]).spawn().is_ok() {
                return true;
            }
        }
    }
    false
}
#[cfg(target_os = "linux")]
fn launch_browser(b: Browser, url: &str) -> bool {
    let bins: &[&str] = match b {
        Browser::Firefox => &["firefox", "firefox-esr"],
        Browser::Chrome => &["google-chrome", "chromium", "chromium-browser"],
        Browser::Edge => &["microsoft-edge"],
        Browser::Brave => &["brave-browser"],
        Browser::Auto => return false,
    };
    bins.iter().any(|bin| {
        std::process::Command::new(bin)
            .args([
                if b == Browser::Firefox {
                    "-new-window"
                } else {
                    "--new-window"
                },
                url,
            ])
            .spawn()
            .is_ok()
    })
}
#[cfg(target_os = "macos")]
fn launch_browser(b: Browser, url: &str) -> bool {
    let name = match b {
        Browser::Firefox => "Firefox",
        Browser::Chrome => "Google Chrome",
        Browser::Edge => "Microsoft Edge",
        Browser::Brave => "Brave Browser",
        Browser::Auto => return false,
    };
    // Firefox already running on macOS may choose a tab; request a separate window via its CLI.
    if b == Browser::Firefox {
        return std::process::Command::new("/Applications/Firefox.app/Contents/MacOS/firefox")
            .args(["-new-window", url])
            .spawn()
            .is_ok();
    }
    std::process::Command::new("/usr/bin/open")
        .args(["-na", name, "--args", "--new-window", url])
        .status()
        .is_ok_and(|s| s.success())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_open_browser_before_install_fallback() {
        let w = Window {
            id: "7".into(),
            app: "firefox.exe".into(),
            title: "Start".into(),
        };
        assert_eq!(
            Browser::Auto.candidates(std::slice::from_ref(&w))[0],
            Browser::Firefox
        );
        assert_eq!(Browser::Chrome.candidates(&[w]), [Browser::Chrome]);
    }
}
