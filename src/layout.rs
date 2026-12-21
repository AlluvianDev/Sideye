use crate::apps::Target;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Pattern {
    Columns,
    Rows,
    Sidebar,
    Grid,
    Single,
    Triple,
    Custom,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub name: String,
    pub pattern: Pattern,
    pub split: u8,
    pub gap: u8,
    pub apps: Vec<Target>,
    #[serde(default)]
    pub frames: Vec<Rect>,
    #[serde(default)]
    pub game: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    #[serde(default)]
    pub schema: u8,
    #[serde(default)]
    pub full_display: bool,
    pub profiles: Vec<Profile>,
    pub active: usize,
    #[serde(default)]
    pub last_applied: Option<usize>,
    pub display: Option<String>,
    pub launch: bool,
    #[serde(default)]
    pub browser: crate::browser::Browser,
    #[serde(default)]
    pub preferences: Preferences,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Preferences {
    pub bindings: std::collections::BTreeMap<String, usize>,
    pub reconnect: bool,
    pub streaming: bool,
    pub auto_updates: Option<bool>,
    pub theme: String,
    pub position: String,
    pub compact_bar: bool,
    pub hide_taskbar: bool,
}
impl Default for Settings {
    fn default() -> Self {
        use Target::*;
        let profile = |name: &str, pattern, apps| Profile {
            name: name.into(),
            pattern,
            split: 50,
            gap: 0,
            apps,
            frames: vec![],
            game: None,
        };
        Self {
            schema: 3,
            full_display: false,
            profiles: vec![
                profile("Chat + music", Pattern::Columns, vec![Vesktop, Spotify]),
                profile(
                    "Game night",
                    Pattern::Sidebar,
                    vec![Youtube, Vesktop, Spotify],
                ),
                profile("Stats", Pattern::Columns, vec![Opgg, Statlocker]),
            ],
            active: 1,
            last_applied: None,
            display: None,
            launch: true,
            browser: Default::default(),
            preferences: Default::default(),
        }
    }
}
impl Settings {
    /// Reserve the hotbar by default on upgrade. Only pre-v2 gaps need migration.
    pub fn upgrade(&mut self) {
        if self.schema >= 3 {
            return;
        }
        let legacy = self.schema == 0;
        let previous = self.schema;
        self.schema = 3;
        self.full_display = false;
        if previous == 2 {
            return;
        }
        for p in &mut self.profiles {
            if p.gap == 8 {
                p.gap = 0;
            }
        }
        if !legacy {
            return;
        }
        for (i, p) in self.profiles.iter_mut().enumerate() {
            if p.name == "Game night"
                && p.apps.len() == 3
                && p.apps.first() == Some(&Target::Youtube)
            {
                p.pattern = Pattern::Sidebar;
                p.split = 50;
                self.active = i;
                break;
            }
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.last_applied.is_some_and(|i| i >= self.profiles.len())
            || self
                .preferences
                .bindings
                .values()
                .any(|&i| i >= self.profiles.len())
            || self.active >= self.profiles.len()
            || self.profiles.len() > 12
        {
            return Err("Choose one of up to 12 layouts.".into());
        }
        let mut games = std::collections::HashSet::new();
        for p in &self.profiles {
            if let Some(g) = &p.game {
                let name = crate::games::normalize(g);
                if name.is_empty()
                    || g.len() > 256
                    || g.contains(['/', '\\'])
                    || g.chars().any(char::is_control)
                {
                    return Err("Enter just the game process name, without a path.".into());
                }
                if !games.insert(name) {
                    return Err("That game is already linked to a different layout.".into());
                }
            }
            if p.name.trim().is_empty() || p.name.chars().count() > 30 {
                return Err("Give each layout a name of 1–30 characters.".into());
            }
            if !(20..=80).contains(&p.split)
                || p.gap > 32
                || if p.pattern == Pattern::Custom {
                    !crate::capture::valid(p)
                } else {
                    !p.frames.is_empty() || p.apps.len() != p.pattern.count()
                }
            {
                return Err(format!("Invalid spacing or zones in {}.", p.name));
            }
            for (i, app) in p.apps.iter().enumerate() {
                app.validate()?;
                if p.apps[..i].contains(app) {
                    return Err("Choose a different app for each zone.".into());
                }
            }
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Rect {
    fn cut(self, vertical: bool, pct: u8, g: i32) -> (Self, Self) {
        let len = if vertical { self.w } else { self.h };
        let first = (len - g) * i32::from(pct) / 100;
        let rest = len - g - first;
        if vertical {
            (
                Self { w: first, ..self },
                Self {
                    x: self.x + first + g,
                    w: rest,
                    ..self
                },
            )
        } else {
            (
                Self { h: first, ..self },
                Self {
                    y: self.y + first + g,
                    h: rest,
                    ..self
                },
            )
        }
    }
}
impl Pattern {
    pub fn count(self) -> usize {
        match self {
            Self::Custom => 0,
            Self::Single => 1,
            Self::Columns | Self::Rows => 2,
            Self::Sidebar | Self::Triple => 3,
            Self::Grid => 4,
        }
    }
}
pub fn zones(area: Rect, scale: f64, p: &Profile) -> Result<Vec<Rect>, String> {
    let px = |v: i32| (v as f64 * scale).round() as i32;
    let g = px(p.gap.into());
    // Gaps only separate adjacent apps. The outer edges meet the monitor.
    let body = area;
    let (a, b) = body.cut(p.pattern != Pattern::Rows, p.split, g);
    let result = match p.pattern {
        Pattern::Custom => crate::capture::restore(p, area)?,
        Pattern::Single => vec![body],
        Pattern::Rows | Pattern::Columns => vec![a, b],
        Pattern::Sidebar => {
            let (c, d) = b.cut(false, 50, g);
            vec![a, c, d]
        }
        Pattern::Triple => {
            let (c, d) = b.cut(true, 50, g);
            vec![a, c, d]
        }
        Pattern::Grid => {
            let (l, t) = a.cut(false, 50, g);
            let (r, u) = b.cut(false, 50, g);
            vec![l, r, t, u]
        }
    };
    if result.iter().any(|r| {
        if p.pattern == Pattern::Custom {
            r.w < 80 || r.h < 60
        } else {
            r.w < px(200) || r.h < px(120)
        }
    }) {
        return Err(
            "Zones are too small. Reduce gaps, move the divider or choose fewer apps.".into(),
        );
    }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layouts_fit_without_overlap() {
        for pattern in [
            Pattern::Columns,
            Pattern::Rows,
            Pattern::Sidebar,
            Pattern::Grid,
            Pattern::Triple,
            Pattern::Single,
        ] {
            for scale in [1., 1.25, 1.5] {
                for split in [35, 50, 60] {
                    let mut p = Settings::default().profiles.remove(0);
                    p.pattern = pattern;
                    p.split = split;
                    let rs = zones(
                        Rect {
                            x: -1921,
                            y: 365,
                            w: 1921,
                            h: 1031,
                        },
                        scale,
                        &p,
                    )
                    .unwrap();
                    assert_eq!(rs.len(), pattern.count());
                    assert_eq!(rs.iter().map(|r| r.w * r.h).sum::<i32>(), 1921 * 1031);
                    for (i, a) in rs.iter().enumerate() {
                        assert!(a.x >= -1921 && a.x + a.w <= 0 && a.y >= 365 && a.y + a.h <= 1396);
                        for b in &rs[..i] {
                            assert!(
                                a.x + a.w <= b.x
                                    || b.x + b.w <= a.x
                                    || a.y + a.h <= b.y
                                    || b.y + b.h <= a.y
                            )
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn odd_pixel_remainder_is_preserved() {
        let p = &Settings::default().profiles[0];
        let r = zones(
            Rect {
                x: 2560,
                y: 365,
                w: 1921,
                h: 1032,
            },
            1.,
            p,
        )
        .unwrap();
        assert_eq!(
            r[0],
            Rect {
                x: 2560,
                y: 365,
                w: 960,
                h: 1032
            }
        );
        assert_eq!(r[1].x + r[1].w, 4481);
        assert_eq!(r[1].w, 961);
    }
    #[test]
    fn gap_is_internal_and_scale_does_not_shrink_the_monitor() {
        let mut p = Settings::default().profiles.remove(0);
        let area = Rect {
            x: 2560,
            y: 365,
            w: 1920,
            h: 1080,
        };
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let r = zones(area, scale, &p).unwrap();
            assert_eq!(
                r,
                [
                    Rect {
                        x: 2560,
                        y: 365,
                        w: 960,
                        h: 1080
                    },
                    Rect {
                        x: 3520,
                        y: 365,
                        w: 960,
                        h: 1080
                    }
                ]
            );
        }
        p.gap = 8;
        let r = zones(area, 1.25, &p).unwrap();
        assert_eq!(r[0].x, 2560);
        assert_eq!(r[1].x + r[1].w, 4480);
        assert_eq!(r[1].x - r[0].x - r[0].w, 10);
    }
    #[test]
    fn invalid_layouts_rejected() {
        let mut s = Settings::default();
        s.validate().unwrap();
        s.profiles[0].apps[1] = Target::Vesktop;
        assert!(s.validate().is_err());
        s.profiles[0].apps.pop();
        assert!(s.validate().is_err());
        s.active = 99;
        assert!(s.validate().is_err());
    }
    #[test]
    fn tiny_display_rejected() {
        assert!(
            zones(
                Rect {
                    x: 0,
                    y: 0,
                    w: 320,
                    h: 230
                },
                1.,
                &Settings::default().profiles[0]
            )
            .is_err()
        );
    }
}
