//! Application updates are managed centrally by the owner.
//!
//! Keep the host entry points as no-ops for compatibility, but never construct an
//! updater, contact a release service, display an update dialog, or self-replace
//! the executable. This preserves reviewed local customizations across updates.

use crate::WordApp;

impl WordApp {
    /// Central management also disables the upstream exit/install hooks.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn disable_self_update(&mut self) {}

    #[cfg(not(target_arch = "wasm32"))]
    pub fn start_pending_update(&mut self) {}

    /// Compatibility entry point; the central manager owns update checks.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_startup_update_check(&mut self, _on: bool) {}
}

pub(crate) fn check(_app: &mut WordApp) {
    #[cfg(test)]
    _app.updates_rt.stub_calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
}

#[derive(Default)]
pub(crate) struct Runtime {
    #[cfg(test)]
    pub(crate) stub_calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}
#[cfg(test)]
impl WordApp {
    pub fn stub_update_check(&mut self) {}
}
pub(crate) fn tick(app: &mut WordApp, _ctx: &egui::Context) {
    let _ = &app.updates_rt;
}
pub(crate) fn run(app: &mut WordApp) {
    let _ = &app.updates_rt;
}
impl WordApp {
    pub fn use_launcher_updates(&mut self) {}
}
