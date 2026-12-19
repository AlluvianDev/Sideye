use crate::layout::{Pattern, Rect};
#[derive(Clone, Copy, Debug, Default)]
pub struct Minimum {
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, serde::Serialize)]
pub struct Plan {
    pub zones: Vec<Rect>,
    pub shared: Vec<usize>,
}

fn split(total: i32, requested: i32, first: i32, second: i32) -> Option<i32> {
    (first + second <= total).then(|| requested.clamp(first, total - second))
}

// A Sidebar has one tall window and two independent right-hand windows.
// Never merge those windows or silently change the user's split.
pub fn adapt(pattern: Pattern, requested: &[Rect], min: &[Minimum]) -> Result<Plan, String> {
    use Pattern::*;
    let mut zones = requested.to_vec();
    if matches!(pattern, Sidebar | Custom) {
        return Ok(Plan {
            zones,
            shared: Vec::new(),
        });
    }
    let first = zones[0];
    let last = zones[zones.len() - 1];
    let w = last.x + last.w - first.x;
    let h = last.y + last.h - first.y;
    let body = Rect { w, h, ..first };
    if let Some((i, m)) = min.iter().enumerate().find(|(_, m)| m.w > w || m.h > h) {
        return Err(format!(
            "Zone {} needs at least {} × {}. The display has {} × {} available. Reduce the gap or choose a larger display.",
            i + 1,
            m.w,
            m.h,
            w,
            h
        ));
    }
    let shared = |zones: Vec<Rect>, start: usize| {
        Ok(Plan {
            shared: (start..zones.len()).collect(),
            zones,
        })
    };
    let all = || shared(vec![body; requested.len()], 0);
    if zones.iter().zip(min).all(|(r, m)| r.w >= m.w && r.h >= m.h) {
        return Ok(Plan {
            zones,
            shared: vec![],
        });
    }
    if pattern == Single {
        return all();
    }
    let second = zones[1];
    let gap = if pattern == Rows {
        second.y - first.y - first.h
    } else {
        second.x - first.x - first.w
    };
    if pattern == Rows {
        let Some(y) = split(h - gap, first.h, min[0].h, min[1].h) else {
            return all();
        };
        zones[0].h = y;
        zones[1].y = first.y + y + gap;
        zones[1].h = h - y - gap;
    } else {
        let (left, right) = match pattern {
            Grid => (min[0].w.max(min[2].w), min[1].w.max(min[3].w)),
            Triple => (min[0].w, min[1].w + gap + min[2].w),
            _ => (min[0].w, min[1].w),
        };
        let Some(x) = split(w - gap, first.w, left, right) else {
            return all();
        };
        let a = Rect { w: x, ..body };
        let b = Rect {
            x: first.x + x + gap,
            w: w - x - gap,
            ..body
        };
        zones[0] = a;
        zones[1] = b;
        match pattern {
            Grid => {
                let (top, lower) = (min[0].h.max(min[1].h), min[2].h.max(min[3].h));
                let Some(y) = split(h - gap, second.h, top, lower) else {
                    return all();
                };
                let down = |r: Rect| Rect {
                    y: r.y + y + gap,
                    h: h - gap - y,
                    ..r
                };
                zones[1].h = y;
                if pattern == Sidebar {
                    zones[2] = down(b)
                } else {
                    zones[0].h = y;
                    zones[2] = down(a);
                    zones[3] = down(b)
                }
            }
            Triple => {
                let middle = ((b.w - gap) / 2).clamp(min[1].w, b.w - gap - min[2].w);
                zones[1].w = middle;
                zones[2] = Rect {
                    x: b.x + middle + gap,
                    w: b.w - middle - gap,
                    ..b
                };
            }
            _ => {}
        }
    }
    Ok(Plan {
        zones,
        shared: vec![],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{Settings, zones};
    fn sidebar() -> Vec<Rect> {
        let mut profile = Settings::default().profiles.remove(1);
        profile.split = 50;
        zones(
            Rect {
                x: 2560,
                y: 365,
                w: 1920,
                h: 1080,
            },
            1.,
            &profile,
        )
        .unwrap()
    }
    #[test]
    fn game_night_never_merges_the_right_hand_apps() {
        let r = sidebar();
        let min = [
            Minimum::default(),
            Minimum { w: 942, h: 501 },
            Minimum { w: 952, h: 682 },
        ];
        let plan = adapt(Pattern::Sidebar, &r, &min).unwrap();
        assert!(plan.shared.is_empty());
        assert_eq!(
            plan.zones,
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
                    h: 540
                },
                Rect {
                    x: 3520,
                    y: 905,
                    w: 960,
                    h: 540
                }
            ]
        );
    }
    #[test]
    fn oversized_hints_cannot_hide_an_app_or_move_the_divider() {
        let mut p = Settings::default().profiles.remove(1);
        for pct in [25, 50, 55, 70] {
            p.split = pct;
            let r = zones(
                Rect {
                    x: -1920,
                    y: -100,
                    w: 1920,
                    h: 1032,
                },
                1.,
                &p,
            )
            .unwrap();
            let plan = adapt(Pattern::Sidebar, &r, &[Minimum { w: 2600, h: 1400 }; 3]).unwrap();
            assert_eq!(plan.zones, r);
            assert!(plan.shared.is_empty());
        }
    }
    #[test]
    fn other_arrangements_keep_their_automatic_sizing() {
        let r = sidebar();
        let pair = [r[0], Rect { h: r[0].h, ..r[1] }];
        assert!(
            adapt(
                Pattern::Columns,
                &pair,
                &[Minimum { w: 2500, h: 100 }, Minimum::default()]
            )
            .is_err()
        );
        let plan = adapt(
            Pattern::Columns,
            &pair,
            &[Minimum::default(), Minimum { w: 972, h: 600 }],
        )
        .unwrap();
        assert_eq!(plan.zones[1].w, 972);
    }
}
