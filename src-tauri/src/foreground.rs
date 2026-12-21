use tauri::Manager;

/// UI only: never read or mutate the stopwatch store, and never change window level.
pub fn show(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        #[cfg(target_os = "macos")]
        if let Err(error) = app.show() {
            eprintln!("Could not activate application: {error}");
        }
        for result in [window.unminimize(), window.show(), window.set_focus()] {
            if let Err(error) = result {
                eprintln!("Could not foreground main window: {error}");
            }
        }
    }
}

/// One pending presentation per absence, shared by sleep and lock notifications.
/// Consuming it on unlock also suppresses a trailing power-on notification.
#[derive(Default)]
pub struct ReturnGate {
    pending: bool,
}

impl ReturnGate {
    pub fn leave(&mut self) {
        self.pending = true;
    }

    pub fn returned(&mut self, locked: bool) -> bool {
        if locked {
            return false;
        }
        std::mem::take(&mut self.pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleep_and_lock_share_one_return_in_either_delivery_order() {
        for wake_first in [true, false] {
            let mut gate = ReturnGate::default();
            gate.leave(); // sleep
            gate.leave(); // lock
            if wake_first {
                assert!(!gate.returned(true)); // wake behind lock screen
            }
            assert!(gate.returned(false)); // unlock
            assert!(!gate.returned(false)); // duplicate unlock or late wake
        }
    }

    #[test]
    fn each_new_absence_can_present_without_a_sleep_or_a_lock() {
        let mut gate = ReturnGate::default();
        for _ in 0..3 {
            gate.leave();
            assert!(gate.returned(false));
            assert!(!gate.returned(false));
        }
    }
}
