use serde_json::{json, Value};
use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

pub fn read_state(path: &Path) -> Result<Value, String> {
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes).unwrap_or(Value::Null)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Value::Null),
        Err(e) => Err(e.to_string()),
    }
}
pub fn write_state(path: &Path, state: &Value) -> Result<(), String> {
    let parent = path.parent().ok_or("Missing parent directory")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let temporary = path.with_extension("tmp");
    let mut file = File::create(&temporary).map_err(|e| e.to_string())?;
    file.write_all(&serde_json::to_vec(state).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    fs::rename(&temporary, path).map_err(|e| e.to_string())?;
    File::open(parent)
        .and_then(|f| f.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(())
}
fn initial() -> Value {
    json!({"version":1,"status":"idle","accumulatedMs":0,"runningSinceEpochMs":null,
        "currentLapStartedAtElapsedMs":0,"laps":[]})
}
fn number(v: &Value) -> Option<u64> {
    v.as_u64().filter(|n| *n <= 9_007_199_254_740_991)
}
// Match the frontend's version-1 validation before native arithmetic or saving.
fn valid(s: &Value) -> bool {
    let Some(accumulated) = number(&s["accumulatedMs"]) else {
        return false;
    };
    let Some(boundary) = number(&s["currentLapStartedAtElapsedMs"]) else {
        return false;
    };
    let Some(laps) = s["laps"].as_array() else {
        return false;
    };
    let running = s["status"] == "running";
    if s["version"] != 1
        || !matches!(s["status"].as_str(), Some("idle" | "running" | "stopped"))
        || (if running {
            number(&s["runningSinceEpochMs"]).is_none()
        } else {
            s.get("runningSinceEpochMs") != Some(&Value::Null)
        })
    {
        return false;
    }
    let mut previous = 0;
    let mut ids = std::collections::HashSet::new();
    for (i, lap) in laps.iter().enumerate() {
        let Some(id) = lap["id"].as_str().filter(|id| !id.is_empty()) else {
            return false;
        };
        let Some(total) = number(&lap["totalElapsedMs"]) else {
            return false;
        };
        if !ids.insert(id)
            || lap["number"].as_u64() != Some(i as u64 + 1)
            || total < previous
            || number(&lap["durationMs"]) != Some(total - previous)
            || number(&lap["createdAtEpochMs"]).is_none()
        {
            return false;
        }
        previous = total;
    }
    boundary == previous
        && (running || previous <= accumulated)
        && (s["status"] != "idle" || (accumulated == 0 && laps.is_empty()))
}

pub struct Store {
    path: PathBuf,
    state: Option<Value>,
    revision: u64,
    error: Option<String>,
    pending_stop: Option<(String, u64)>,
}
impl Store {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            state: None,
            revision: 0,
            error: None,
            pending_stop: None,
        }
    }
    fn ensure_loaded(&mut self) -> Result<(), String> {
        if self.state.is_none() {
            let state = read_state(&self.path)?;
            self.state = Some(if valid(&state) { state } else { initial() });
            // If startup storage was unavailable, reconcile the first received event
            // before exposing a recovered running state to the UI.
            if let Some((reason, received_at)) = self.pending_stop.take() {
                self.automatic_stop(&reason, received_at)?;
            }
        }
        Ok(())
    }
    pub fn snapshot(&mut self) -> Result<Value, String> {
        self.ensure_loaded()?;
        Ok(json!({"state":self.state,"revision":self.revision,"persistenceError":self.error}))
    }
    pub fn save(&mut self, state: Value, expected_revision: u64) -> Result<Value, String> {
        self.save_with(state, expected_revision, write_state)
    }
    fn save_with(
        &mut self,
        state: Value,
        expected_revision: u64,
        write: impl FnOnce(&Path, &Value) -> Result<(), String>,
    ) -> Result<Value, String> {
        self.ensure_loaded()?;
        // A stale UI can never resurrect a running snapshot after a native stop.
        if expected_revision != self.revision {
            return self.snapshot();
        }
        if !valid(&state) {
            return Err("Invalid stopwatch state".into());
        }
        self.revision += 1;
        match write(&self.path, &state) {
            Ok(()) => { self.state = Some(state); self.error = None; }
            Err(e) => self.error = Some(format!("Could not save this action. The previous state is retained in memory; disk state is uncertain. Please retry. ({e})")),
        }
        self.snapshot()
    }
    pub fn automatic_stop(&mut self, reason: &str, received_at: u64) -> Result<Value, String> {
        self.stop_with(reason, received_at, write_state)
    }
    fn stop_with(
        &mut self,
        reason: &str,
        received_at: u64,
        write: impl FnOnce(&Path, &Value) -> Result<(), String>,
    ) -> Result<Value, String> {
        // Invalidate pending proposals even when idle/stopped (e.g. a Start in transit).
        self.revision += 1;
        if let Err(error) = self.ensure_loaded() {
            self.pending_stop
                .get_or_insert_with(|| (reason.to_owned(), received_at));
            return Err(error);
        }
        let state = self.state.as_mut().unwrap();
        if state["status"] == "running" {
            let total = state["accumulatedMs"]
                .as_u64()
                .unwrap()
                .saturating_add(
                    received_at.saturating_sub(state["runningSinceEpochMs"].as_u64().unwrap()),
                )
                .max(state["currentLapStartedAtElapsedMs"].as_u64().unwrap());
            state["accumulatedMs"] = json!(total);
            state["status"] = json!("stopped");
            state["runningSinceEpochMs"] = Value::Null;
            state["lastAutomaticStop"] = json!({"reason":reason,"atEpochMs":received_at});
            // Retain the frozen in-memory state even if storage fails. Never report success.
            self.error = write(&self.path, state).err().map(|e|
                format!("Automatically stopped, but could not save it. The stopwatch is frozen in memory; the stop may be lost if you quit. Resume or Reset to retry saving. ({e})"));
        }
        self.snapshot()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Arc, Mutex,
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    struct Fixture {
        store: Store,
        dir: PathBuf,
    }
    impl Fixture {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(format!(
                "stopwatch-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            Self {
                store: Store::new(dir.join("stopwatch.json")),
                dir,
            }
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }
    fn running() -> Value {
        let mut s = initial();
        s["status"] = json!("running");
        s["runningSinceEpochMs"] = json!(1000);
        s
    }
    #[test]
    fn atomic_persistence_and_legacy_corrupt_recovery() {
        let mut f = Fixture::new();
        assert_eq!(f.store.snapshot().unwrap()["state"], initial());
        f.store.save(running(), 0).unwrap();
        assert_eq!(read_state(&f.store.path).unwrap(), running());
        assert!(!f.store.path.with_extension("tmp").exists());
        assert_eq!(
            Store::new(f.store.path.clone()).snapshot().unwrap()["state"],
            running()
        );
        fs::write(&f.store.path, b"corrupt").unwrap();
        assert_eq!(
            Store::new(f.store.path.clone()).snapshot().unwrap()["state"],
            initial()
        );
    }
    #[test]
    fn stops_at_received_time_restores_and_resumes_same_lap() {
        let mut f = Fixture::new();
        f.store.save(running(), 0).unwrap();
        let frozen = f.store.automatic_stop("lock", 1000 + 40 * 60_000).unwrap();
        assert_eq!(frozen["state"]["accumulatedMs"], 40 * 60_000);
        assert_eq!(frozen["state"]["laps"], json!([]));
        assert_eq!(frozen["state"]["currentLapStartedAtElapsedMs"], 0);
        let mut restored = Store::new(f.store.path.clone());
        let mut state = restored.snapshot().unwrap()["state"].clone();
        assert_eq!(state, frozen["state"]);
        assert_eq!(state["status"], "stopped");
        state["status"] = json!("running");
        state["runningSinceEpochMs"] = json!(1000 + 60 * 60_000);
        state.as_object_mut().unwrap().remove("lastAutomaticStop");
        restored.save(state, 0).unwrap();
        let result = restored
            .automatic_stop("sleep", 1000 + 80 * 60_000)
            .unwrap();
        assert_eq!(result["state"]["accumulatedMs"], 60 * 60_000);
        assert_eq!(result["state"]["laps"], json!([]));
        assert_eq!(result["state"]["currentLapStartedAtElapsedMs"], 0);
    }
    #[test]
    fn preserves_completed_laps_and_current_boundary() {
        let mut f = Fixture::new();
        let mut state = running();
        state["currentLapStartedAtElapsedMs"] = json!(2000);
        state["laps"] = json!([{"id":"lap1","number":1,"durationMs":2000,"totalElapsedMs":2000,"createdAtEpochMs":3000}]);
        f.store.save(state.clone(), 0).unwrap();
        let stop = f.store.automatic_stop("sleep", 5000).unwrap();
        assert_eq!(stop["state"]["laps"], state["laps"]);
        assert_eq!(stop["state"]["currentLapStartedAtElapsedMs"], 2000);
        assert_eq!(stop["state"]["accumulatedMs"], 4000);
    }
    #[test]
    fn repeated_stopped_and_idle_events_do_not_write_or_change_state() {
        let mut f = Fixture::new();
        let idle = f
            .store
            .stop_with("lock", 100, |_, _| panic!("idle write"))
            .unwrap();
        assert_eq!(idle["state"], initial());
        f.store.save(running(), 1).unwrap();
        let first = f.store.automatic_stop("lock", 5000).unwrap();
        let again = f
            .store
            .stop_with("sleep", 9000, |_, _| panic!("duplicate write"))
            .unwrap();
        assert_eq!(again["state"], first["state"]);
        let mut manual = first["state"].clone();
        manual.as_object_mut().unwrap().remove("lastAutomaticStop");
        f.store.save(manual.clone(), 4).unwrap();
        assert_eq!(
            f.store
                .stop_with("lock", 10000, |_, _| panic!("stopped write"))
                .unwrap()["state"],
            manual
        );
    }
    #[test]
    fn stale_start_or_lap_cannot_overwrite_stop() {
        let mut f = Fixture::new();
        f.store.automatic_stop("lock", 5000).unwrap();
        assert_eq!(f.store.save(running(), 0).unwrap()["state"], initial());
        f.store.save(running(), 1).unwrap();
        let stopped = f.store.automatic_stop("sleep", 8000).unwrap();
        assert_eq!(f.store.save(running(), 2).unwrap(), stopped);
        assert_eq!(read_state(&f.store.path).unwrap(), stopped["state"]);
    }
    #[test]
    fn native_stop_waits_for_in_progress_write_then_persists_captured_timestamp() {
        for lap in [false, true] {
            let f = Fixture::new();
            let shared = Arc::new(Mutex::new(Store::new(f.store.path.clone())));
            let mut proposed = running();
            if lap {
                shared.lock().unwrap().save(running(), 0).unwrap();
                proposed["currentLapStartedAtElapsedMs"] = json!(2000);
                proposed["laps"] = json!([{"id":"lap1","number":1,"durationMs":2000,"totalElapsedMs":2000,"createdAtEpochMs":3000}]);
            }
            let (entered_tx, entered_rx) = mpsc::channel();
            let (release_tx, release_rx) = mpsc::channel();
            let saver = shared.clone();
            let writer = std::thread::spawn(move || {
                saver
                    .lock()
                    .unwrap()
                    .save_with(proposed, u64::from(lap), |path, state| {
                        entered_tx.send(()).unwrap();
                        release_rx.recv().unwrap();
                        write_state(path, state)
                    })
                    .unwrap()
            });
            entered_rx.recv().unwrap();
            let stopper = shared.clone();
            let (received_tx, received_rx) = mpsc::channel();
            let event = std::thread::spawn(move || {
                let received_at = 5000;
                received_tx.send(()).unwrap();
                stopper
                    .lock()
                    .unwrap()
                    .automatic_stop("sleep", received_at)
                    .unwrap()
            });
            received_rx.recv().unwrap();
            release_tx.send(()).unwrap();
            let old_response = writer.join().unwrap();
            let stopped = event.join().unwrap();
            assert!(stopped["revision"].as_u64() > old_response["revision"].as_u64());
            assert_eq!(stopped["state"]["status"], "stopped");
            assert_eq!(stopped["state"]["accumulatedMs"], 4000);
            assert_eq!(
                stopped["state"]["laps"].as_array().unwrap().len(),
                usize::from(lap)
            );
            assert_eq!(read_state(&f.store.path).unwrap(), stopped["state"]);
        }
    }
    #[test]
    fn failed_auto_save_stays_frozen_and_error_survives_reads_and_repeated_events() {
        let mut f = Fixture::new();
        f.store.save(running(), 0).unwrap();
        let failed = f
            .store
            .stop_with("lock", 5000, |_, _| Err("disk full".into()))
            .unwrap();
        assert_eq!(failed["state"]["status"], "stopped");
        assert!(failed["persistenceError"]
            .as_str()
            .unwrap()
            .contains("could not save"));
        assert_eq!(f.store.snapshot().unwrap(), failed);
        assert_eq!(
            f.store.automatic_stop("sleep", 9000).unwrap()["persistenceError"],
            failed["persistenceError"]
        );
        assert_eq!(read_state(&f.store.path).unwrap()["status"], "running");
        let result = f.store.save(initial(), 3).unwrap();
        assert!(result["persistenceError"].is_null());
    }
    #[test]
    fn read_failure_is_not_treated_as_empty_state() {
        let mut f = Fixture::new();
        fs::create_dir_all(&f.store.path).unwrap();
        assert!(f.store.snapshot().is_err());
        assert!(f.store.save(initial(), 0).is_err());
        assert!(f.store.automatic_stop("sleep", 5000).is_err());
    }
    #[test]
    fn retries_initial_read_failure_with_original_event_time() {
        let mut f = Fixture::new();
        fs::create_dir_all(&f.store.path).unwrap();
        assert!(f.store.automatic_stop("lock", 5000).is_err());
        assert!(f.store.automatic_stop("sleep", 9000).is_err());
        fs::remove_dir(&f.store.path).unwrap();
        write_state(&f.store.path, &running()).unwrap();
        let recovered = f.store.snapshot().unwrap();
        assert_eq!(recovered["state"]["status"], "stopped");
        assert_eq!(recovered["state"]["accumulatedMs"], 4000);
        assert_eq!(
            recovered["state"]["lastAutomaticStop"],
            json!({"reason":"lock","atEpochMs":5000})
        );
        assert_eq!(read_state(&f.store.path).unwrap(), recovered["state"]);
    }
}
