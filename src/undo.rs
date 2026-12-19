use crate::{apps::Window, platform};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct History(Arc<Mutex<Vec<platform::Previous>>>);

impl History {
    pub fn remember(&self, windows: &[Window]) -> Result<(), String> {
        let previous = platform::previous(windows)?;
        *self.0.lock().map_err(crate::error)? = previous;
        Ok(())
    }
    pub fn restore(&self) -> Result<(), String> {
        let mut previous = self.0.lock().map_err(crate::error)?;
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
