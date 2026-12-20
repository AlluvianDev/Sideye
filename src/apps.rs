use crate::{browser::Browser, fit, layout::Pattern};
use crate::{
    layout::{Profile, Rect},
    platform,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Vesktop,
    Discord,
    Spotify,
    Music,
    Opgg,
    Statlocker,
    Youtube,
    Twitch,
    Process(String),
}

#[derive(Clone, Debug, Deserialize)]
pub struct Window {
    pub id: String,
    pub app: String,
    pub title: String,
}

impl Target {
    pub fn validate(&self) -> Result<(), String> {
        if let Self::Process(name) = self
            && (name.trim().is_empty() || name.len() > 256 || name.chars().any(char::is_control))
        {
            return Err("Choose a valid running app.".into());
        }
        Ok(())
    }
    pub(crate) fn label(&self) -> &str {
        match self {
            Self::Vesktop => "Vesktop",
            Self::Discord => "Discord",
            Self::Spotify => "Spotify",
            Self::Music => "YouTube Music",
            Self::Opgg => "OP.GG",
            Self::Statlocker => "Statlocker",
            Self::Youtube => "YouTube",
            Self::Twitch => "Twitch",
            Self::Process(n) => n,
        }
    }
    fn website(&self) -> Option<&'static str> {
        match self {
            Self::Discord | Self::Vesktop => Some("https://discord.com/app"),
            Self::Spotify => Some("https://open.spotify.com/"),
            Self::Music => Some("https://music.youtube.com/"),
            Self::Opgg => Some("https://www.op.gg/"),
            Self::Statlocker => Some("https://statlocker.gg/"),
            Self::Youtube => Some("https://www.youtube.com/"),
            Self::Twitch => Some("https://www.twitch.tv/"),
            Self::Process(_) => None,
        }
    }
    pub(crate) fn score(&self, w: &Window) -> u8 {
        let app = w.app.to_lowercase();
        let app = app.trim_end_matches(".exe");
        let label = self.label().to_lowercase();
        if let Self::Process(name) = self {
            return if w.app.eq_ignore_ascii_case(name) {
                3
            } else {
                0
            };
        }
        if app == label
            || matches!(
                (self, app),
                (Self::Music, "youtube-music" | "youtubemusic" | "pear")
                    | (Self::Opgg, "opgg" | "op.gg desktop")
                    | (Self::Discord, "discordcanary" | "discordptb")
            )
        {
            return 3;
        }
        if Browser::identify(app).is_none() && !matches!(app, "opera" | "vivaldi" | "safari") {
            return 0;
        }
        let t = w.title.to_lowercase();
        let site = if matches!(self, Self::Vesktop) {
            "discord"
        } else {
            &label
        };
        if matches!(self, Self::Youtube) && t.contains("youtube music") {
            return 0;
        }
        if matches!(self, Self::Youtube | Self::Music) {
            // Avoid search results such as "YouTube - Google Search".
            let plain = t
                .trim_end_matches(" — mozilla firefox")
                .trim_end_matches(" - mozilla firefox")
                .trim_end_matches(" - google chrome")
                .trim_end_matches(" - brave")
                .split(" - personal - microsoft")
                .next()
                .unwrap_or(&t);
            let brand = plain.ends_with(site)
                || plain.contains(&format!("{site} - microsoft edge"))
                || plain.contains(&format!("{site} - profile "));
            return u8::from(brand);
        }
        if t.contains(site) { 1 } else { 0 }
    }
    fn launch(&self, browser: Browser, windows: &[Window]) -> Result<(), String> {
        let Some(url) = self.website() else {
            return Err("Open the selected app first.".into());
        };
        if matches!(self, Self::Vesktop | Self::Discord | Self::Spotify)
            && platform::native(self.label())
        {
            return Ok(());
        }
        if matches!(self, Self::Youtube | Self::Music) {
            return browser.launch(url, windows);
        }
        platform::web(url)
    }
}
fn select<'a>(
    target: &Target,
    windows: &'a [Window],
    used: &HashSet<String>,
    browser: Browser,
) -> Option<&'a Window> {
    windows
        .iter()
        .rev()
        .filter(|w| {
            !matches!(target, Target::Youtube | Target::Music)
                || browser == Browser::Auto
                || Browser::identify(&w.app) == Some(browser)
        })
        .filter(|w| !used.contains(&w.id) && target.score(w) > 0)
        .max_by_key(|w| target.score(w))
}

/// Predict the visible layout using only already-open windows. No launch or move.
pub fn inspect(
    profile: &Profile,
    rects: &[Rect],
    browser: Browser,
    scale: f64,
) -> Result<(fit::Plan, Option<Browser>), String> {
    let windows = platform::list()?;
    let mut used = HashSet::new();
    let mut detected = None;
    let mut mins = Vec::new();
    for target in &profile.apps {
        let chosen = select(target, &windows, &used, browser);
        if matches!(target, Target::Youtube | Target::Music) {
            detected = chosen.and_then(|w| Browser::identify(&w.app)).or_else(|| {
                if browser != Browser::Auto {
                    Some(browser)
                } else {
                    windows.iter().find_map(|w| Browser::identify(&w.app))
                }
            });
        }
        mins.push(if let Some(w) = chosen {
            used.insert(w.id.clone());
            if matches!(profile.pattern, Pattern::Sidebar | Pattern::Custom) {
                Default::default()
            } else {
                platform::minimum(w, scale)
            }
        } else {
            Default::default()
        });
    }
    Ok((fit::adapt(profile.pattern, rects, &mins)?, detected))
}
// Resolve all targets before moving any windows. Never reuse one browser window for two zones.
pub type Shared = Vec<(usize, Window, Rect)>;
pub struct Context {
    #[cfg(windows)]
    pub dir: std::path::PathBuf,
    pub history: crate::undo::History,
    pub paths: crate::library::Paths,
    pub batch: Option<u32>,
}
pub fn arrange(
    profile: Profile,
    rects: Vec<Rect>,
    launch: bool,
    browser: Browser,
    scale: f64,
    login: bool,
    context: Context,
) -> Result<(Shared, Vec<Window>), String> {
    platform::authorize()?;
    let mut windows = platform::list()?;
    let Context {
        #[cfg(windows)]
        dir,
        history,
        paths,
        batch,
    } = context;
    let since = Instant::now();
    let mut failed = vec![];
    let mut started = HashSet::new();
    let deadline = Instant::now() + Duration::from_secs(if login { 45 } else { 15 });
    let chosen;
    loop {
        let mut used = HashSet::new();
        // Resolve specific sites before generic browser processes, then restore
        // the original zone order for placement and stacking.
        let mut ordered = vec![None; profile.apps.len()];
        let mut missing = vec![];
        let mut order: Vec<_> = profile.apps.iter().enumerate().collect();
        order.sort_by_key(|(_, target)| matches!(target, Target::Process(_)));
        for (i, target) in order {
            if let Some(w) = select(target, &windows, &used, browser) {
                used.insert(w.id.clone());
                ordered[i] = Some(w.clone());
            } else {
                missing.push(target.label());
                if launch
                    && (!login || since.elapsed() >= Duration::from_secs(3))
                    && started.insert(i)
                    && let Err(e) = match target {
                        Target::Process(n) if paths.contains_key(n) => {
                            crate::library::start(&paths[n], n)
                        }
                        #[cfg(windows)]
                        Target::Process(n) if n.eq_ignore_ascii_case("spotifast.exe") => {
                            if platform::native("Spotifast") {
                                Ok(())
                            } else {
                                Err("Choose Spotifast.exe under Settings → Launchers.".into())
                            }
                        }
                        _ => target.launch(browser, &windows),
                    }
                {
                    failed.push(format!("{}: {e}", target.label()))
                }
            }
        }
        if missing.is_empty() {
            chosen = ordered.into_iter().flatten().collect::<Vec<_>>();
            break;
        }
        if Instant::now() >= deadline || (!login && (!launch || started.len() == failed.len())) {
            return Err(format!(
                "No separate window for {}. Open each app in its own window, then retry. {}",
                missing.join(", "),
                failed.join(" ")
            ));
        }
        thread::sleep(Duration::from_millis(400));
        windows = platform::list()?;
    }
    if login {
        thread::sleep(Duration::from_millis(1200));
    }
    // Restoring a maximized window or changing DPI can update its minimum.
    // Re-plan once on a rejected resize, after the window has settled.
    for pass in 0..2 {
        failed.clear();
        let minimums = if matches!(profile.pattern, Pattern::Sidebar | Pattern::Custom) {
            Vec::new()
        } else {
            chosen.iter().map(|w| platform::minimum(w, scale)).collect()
        };
        let plan = fit::adapt(profile.pattern, &rects, &minimums)?;
        if pass == 0 {
            history.remember(&chosen, batch)?;
        }
        // Raise the first shared app last so it starts at the front.
        let place = if matches!(profile.pattern, Pattern::Sidebar | Pattern::Custom) {
            platform::tile
        } else {
            platform::place
        };
        for (i, w) in chosen.iter().enumerate().rev() {
            if let Err(e) = place(w, plan.zones[i]) {
                failed.push(format!("{}: {e}", profile.apps[i].label()));
            }
        }
        #[cfg(windows)]
        if failed.is_empty() && matches!(profile.pattern, Pattern::Sidebar | Pattern::Custom) {
            // A responsive app may reassert its preferred size after WM_SIZE.
            thread::sleep(Duration::from_millis(350));
            for (i, w) in chosen.iter().enumerate() {
                if let Err(e) = platform::verify_tile(w, plan.zones[i]) {
                    failed.push(format!("{}: {e}", profile.apps[i].label()));
                }
            }
        }
        if !failed.is_empty() {
            #[cfg(windows)]
            if pass == 1 && matches!(profile.pattern, Pattern::Custom | Pattern::Sidebar) {
                for (i, w) in chosen.iter().enumerate() {
                    crate::limits::learn(&dir, &profile.apps[i], scale, w, plan.zones[i]);
                }
            }
            if pass == 0 && cfg!(windows) {
                continue;
            }
            break;
        }
        let shared = plan
            .shared
            .into_iter()
            .map(|i| (i, chosen[i].clone(), plan.zones[i]))
            .collect();
        return Ok((shared, chosen));
    }
    Err(failed.join("\n"))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn win(app: &str, title: &str) -> Window {
        Window {
            id: app.into(),
            app: app.into(),
            title: title.into(),
        }
    }
    #[test]
    fn native_preferred_and_used_windows_excluded() {
        let ws = [win("chrome.exe", "Discord"), win("Vesktop.exe", "General")];
        let mut used = HashSet::new();
        assert_eq!(
            select(&Target::Vesktop, &ws, &used, Browser::Auto)
                .unwrap()
                .id,
            "Vesktop.exe"
        );
        used.insert("Vesktop.exe".into());
        assert_eq!(
            select(&Target::Vesktop, &ws, &used, Browser::Auto)
                .unwrap()
                .id,
            "chrome.exe"
        );
    }
    #[test]
    fn youtube_matches_browser_and_avoids_search_results() {
        let ws = [
            win("firefox.exe", "My track - YouTube — Mozilla Firefox"),
            win("chrome.exe", "YouTube - Google Chrome"),
            win("chrome.exe", "YouTube - Google Search - Google Chrome"),
        ];
        assert_eq!(
            select(&Target::Youtube, &ws, &HashSet::new(), Browser::Chrome)
                .unwrap()
                .title,
            ws[1].title
        );
        assert_eq!(
            select(&Target::Youtube, &ws, &HashSet::new(), Browser::Auto)
                .unwrap()
                .id,
            "firefox.exe"
        );
        assert_eq!(Target::Youtube.score(&ws[2]), 0);
    }
    #[test]
    fn avoid_moving_unrelated_apps() {
        assert_eq!(Target::Spotify.score(&win("notepad.exe", "Spotify")), 0);
        assert_eq!(
            Target::Youtube.score(&win("msedge.exe", "YouTube Music")),
            0
        );
        assert_eq!(
            Target::Process("foobar".into()).score(&win("foobar2000", "")),
            0
        );
    }
    #[test]
    fn unknown_process_never_executed() {
        assert!(
            Target::Process("Some player".into())
                .launch(Browser::Auto, &[])
                .is_err()
        );
    }
}
