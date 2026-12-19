use crate::{
    apps::{Target, Window},
    layout::{Pattern, Profile, Rect},
};

// Store edges in millionths of the available display, never window titles or handles.
const UNIT: i32 = 1_000_000;
fn scale(value: i32, from: i32, to: i32) -> i32 {
    ((i64::from(value) * i64::from(to) + i64::from(from) / 2) / i64::from(from)) as i32
}
fn map(r: Rect, src: Rect, dst: Rect) -> Rect {
    let x = |n| dst.x + scale(n - src.x, src.w, dst.w);
    let y = |n| dst.y + scale(n - src.y, src.h, dst.h);
    Rect {
        x: x(r.x),
        y: y(r.y),
        w: x(r.x + r.w) - x(r.x),
        h: y(r.y + r.h) - y(r.y),
    }
}
const BASIS: Rect = Rect {
    x: 0,
    y: 0,
    w: UNIT,
    h: UNIT,
};
pub fn valid(p: &Profile) -> bool {
    (1..=12).contains(&p.frames.len())
        && p.frames.len() == p.apps.len()
        && p.frames.iter().all(|r| {
            r.x >= 0 && r.y >= 0 && r.w > 0 && r.h > 0 && r.x <= UNIT - r.w && r.y <= UNIT - r.h
        })
}
pub fn restore(p: &Profile, area: Rect) -> Result<Vec<Rect>, String> {
    if !valid(p) {
        return Err("Invalid Custom layout. Capture your windows again.".into());
    }
    Ok(p.frames.iter().map(|&r| map(r, BASIS, area)).collect())
}

pub fn snapshot(area: Rect, windows: Vec<(Window, Rect)>) -> Result<Profile, String> {
    if area.w <= 0 || area.h <= 0 {
        return Err("No usable display area.".into());
    }
    let mut p = Profile {
        name: "Custom".into(),
        pattern: Pattern::Custom,
        split: 50,
        gap: 0,
        apps: vec![],
        frames: vec![],
        game: None,
    };
    for (window, r) in windows {
        let app = window.app.to_lowercase();
        if matches!(
            app.trim_end_matches(".exe"),
            "sideye"
                | "sidecar"
                | "shellexperiencehost"
                | "searchhost"
                | "startmenuexperiencehost"
                | "textinputhost"
        ) || app.starts_with("sidecar-")
            || app.starts_with("sideye-")
        {
            continue;
        }
        let x = r.x.max(area.x);
        let y = r.y.max(area.y);
        let w = (r.x + r.w).min(area.x + area.w) - x;
        let h = (r.y + r.h).min(area.y + area.h) - y;
        if w < 80 || h < 60 || 2 * i64::from(w) * i64::from(h) < i64::from(r.w) * i64::from(r.h) {
            continue;
        }
        let target = [
            Target::Vesktop,
            Target::Discord,
            Target::Spotify,
            Target::Music,
            Target::Youtube,
            Target::Opgg,
            Target::Statlocker,
            Target::Twitch,
        ]
        .into_iter()
        .find(|t| {
            t.score(&window) == 3
                || (matches!(t, Target::Music | Target::Youtube) && t.score(&window) > 0)
        })
        .unwrap_or(Target::Process(window.app));
        if p.apps.contains(&target) {
            continue;
        }
        p.apps.push(target);
        p.frames.push(map(Rect { x, y, w, h }, area, BASIS));
        if p.apps.len() == 12 {
            break;
        }
    }
    if p.apps.is_empty() {
        return Err(
            "No app windows found on this display. Restore minimized apps and try Custom again."
                .into(),
        );
    }
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn window(app: &str) -> Window {
        Window {
            id: "1".into(),
            app: app.into(),
            title: "Private video - YouTube".into(),
        }
    }
    #[test]
    fn capture_clips_and_scales_without_storing_titles() {
        let a = Rect {
            x: -1920,
            y: 415,
            w: 1920,
            h: 982,
        };
        let left = Rect {
            y: 365,
            h: 1032,
            w: 960,
            ..a
        };
        let right = Rect {
            x: -960,
            y: 906,
            w: 960,
            h: 491,
        };
        let p = snapshot(
            a,
            vec![
                (window("firefox.exe"), left),
                (window("Spotify.exe"), right),
                (window("Spotify.exe"), left),
                (window("other"), Rect { x: 0, ..a }),
            ],
        )
        .unwrap();
        assert_eq!(p.apps, vec![Target::Youtube, Target::Spotify]);
        assert!(!serde_json::to_string(&p).unwrap().contains("Private"));
        assert_eq!(restore(&p, a).unwrap(), vec![Rect { w: 960, ..a }, right]);
        assert_eq!(
            restore(
                &p,
                Rect {
                    x: 0,
                    y: 0,
                    w: 1600,
                    h: 900
                }
            )
            .unwrap()[1],
            Rect {
                x: 800,
                y: 450,
                w: 800,
                h: 450
            }
        );
    }
    #[test]
    fn reject_invalid_or_empty_capture() {
        assert!(snapshot(BASIS, vec![]).is_err());
        let mut p = snapshot(BASIS, vec![(window("player.exe"), BASIS)]).unwrap();
        p.frames[0].x = i32::MAX;
        assert!(restore(&p, BASIS).is_err());
    }
}
