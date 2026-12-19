use crate::{apps::Window, platform};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct History(Arc<Mutex<Snapshot>>);
#[derive(Default)]
struct Snapshot {
    batch: Option<u32>,
    ids: Vec<String>,
    entries: Vec<platform::Previous>,
}

impl History {
    pub fn remember(&self, windows: &[Window], batch: Option<u32>) -> Result<(), String> {
        let previous = platform::previous(windows)?;
        let mut snapshot = self.0.lock().map_err(crate::error)?;
        if batch.is_none() || snapshot.batch != batch {
            *snapshot = Snapshot {
                batch,
                ..Default::default()
            };
        }
        if windows.iter().any(|w| snapshot.ids.contains(&w.id)) {
            return Err(
                "Two displays matched the same window. Choose different apps for each display."
                    .into(),
            );
        }
        snapshot.entries.extend(previous);
        snapshot.ids.extend(windows.iter().map(|w| w.id.clone()));
        Ok(())
    }
    pub fn restore(&self) -> Result<(), String> {
        let mut snapshot = self.0.lock().map_err(crate::error)?;
        let previous = &mut snapshot.entries;
        if previous.is_empty() {
            return Err("No arrangement to undo in this session.".into());
        }
        let mut failures = vec![];
        previous.retain(|item| match platform::restore(item) {
            Ok(()) => false,
            Err(e) => {
                failures.push(e);
                true
            }
        });
        if failures.is_empty() {
            Ok(())
        } else {
            Err(failures.join("\n"))
        }
    }
}
#[test]
fn no_history_has_clear_message() {
    assert!(
        History::default()
            .restore()
            .unwrap_err()
            .contains("No arrangement")
    );
}
