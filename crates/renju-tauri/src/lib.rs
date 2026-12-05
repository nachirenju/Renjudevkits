//! Tauri command adapter; board state belongs to independent sessions.
mod documents;
mod images;
mod primla_vct;
pub use primla_vct::*;
pub use documents::renju_workspace_storage;
pub use images::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
pub use tauri_plugin_clipboard_manager as clipboard;
pub use tauri_plugin_dialog as dialog;
#[derive(Default)]
struct AnalysisJobs {
    running: BTreeMap<String, (String, Arc<AtomicBool>)>,
    cancelled: BTreeSet<(String, String)>,
}
#[derive(Default)]
pub struct SessionStore {
    sessions: Mutex<BTreeMap<String, renju_session::Session>>,
    jobs: Mutex<AnalysisJobs>,
}
impl SessionStore {
    pub fn execute(&self, id: &str, request: &str) -> String {
        let mut sessions = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
        if sessions.len() >= 128 && !sessions.contains_key(id) {
            return "{\"ok\":false,\"snapshot\":null,\"data\":null,\"error\":\"session limit\"}"
                .into();
        }
        sessions.entry(id.into()).or_default().execute_json(request)
    }
    pub fn close(&self, id: &str) {
        self.sessions
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(id);
        for (session, cancel) in self
            .jobs
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .running
            .values()
        {
            if session == id {
                cancel.store(true, Ordering::Relaxed)
            }
        }
    }
    pub fn begin_analysis(&self, session: &str, id: &str) -> Result<Arc<AtomicBool>, String> {
        let mut jobs = self.jobs.lock().unwrap_or_else(|p| p.into_inner());
        if jobs.running.len() >= 4
            || jobs.running.contains_key(id)
            || id.len() > 128
            || session.len() > 128
        {
            return Err("analysis job limit or duplicate ID".into());
        }
        let cancelled = jobs.cancelled.remove(&(session.into(), id.into()));
        let flag = Arc::new(AtomicBool::new(cancelled));
        jobs.running
            .insert(id.into(), (session.into(), flag.clone()));
        Ok(flag)
    }
    pub fn cancel_analysis(&self, session: &str, id: &str) {
        let mut jobs = self.jobs.lock().unwrap_or_else(|p| p.into_inner());
        if let Some((owner, flag)) = jobs.running.get(id) {
            if owner == session {
                flag.store(true, Ordering::Relaxed)
            }
        } else if id.len() <= 128 && session.len() <= 128 {
            if jobs.cancelled.len() >= 128 {
                jobs.cancelled.pop_first();
            }
            jobs.cancelled.insert((session.into(), id.into()));
        }
    }
    pub fn finish_analysis(&self, id: &str) {
        self.jobs
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .running
            .remove(id);
    }
}
mod commands {
    use super::SessionStore;
    #[tauri::command]
    pub fn renju_command(
        session_id: String,
        request: String,
        state: tauri::State<'_, SessionStore>,
    ) -> String {
        state.execute(&session_id, &request)
    }
    #[tauri::command]
    pub fn renju_close_session(session_id: String, state: tauri::State<'_, SessionStore>) {
        state.close(&session_id)
    }
    #[tauri::command]
    pub async fn renju_analyze(
        session_id: String,
        job_id: String,
        request: String,
        state: tauri::State<'_, SessionStore>,
    ) -> Result<String, String> {
        let flag = state.begin_analysis(&session_id, &job_id)?;
        let result = tauri::async_runtime::spawn_blocking(move || {
            renju_session::analyze_json(&request, flag)
        })
        .await;
        state.finish_analysis(&job_id);
        result.map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub fn renju_cancel_analysis(
        session_id: String,
        job_id: String,
        state: tauri::State<'_, SessionStore>,
    ) {
        state.cancel_analysis(&session_id, &job_id)
    }
}
pub use commands::*;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancellation_races_ownership_and_limits() {
        let store = SessionStore::default();
        store.cancel_analysis("s", "early");
        let flag = store.begin_analysis("s", "early").unwrap();
        assert!(flag.load(Ordering::Relaxed));
        store.finish_analysis("early");
        let flag = store.begin_analysis("s", "running").unwrap();
        store.cancel_analysis("other", "running");
        assert!(!flag.load(Ordering::Relaxed));
        store.cancel_analysis("s", "running");
        assert!(flag.load(Ordering::Relaxed));
        assert!(store.begin_analysis("s", "running").is_err());
        let flag = store.begin_analysis("s", "closing").unwrap();
        store.close("s");
        assert!(flag.load(Ordering::Relaxed));
        for i in 0..200 {
            store.cancel_analysis("s", &i.to_string());
        }
        assert_eq!(store.jobs.lock().unwrap().cancelled.len(), 128);
    }
}
