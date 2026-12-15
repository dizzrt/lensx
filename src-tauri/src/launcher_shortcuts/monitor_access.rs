//! User-initiated Input Monitoring operations, independent of tap ownership.
use super::*;
use std::future::Future;
use tokio::sync::{Mutex as AsyncMutex, OwnedMutexGuard};

const INPUT_MONITORING_SETTINGS: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent";

#[derive(Debug, Eq, PartialEq, serde::Serialize)]
pub struct SettingsReceipt {
    opened: bool,
}

fn unavailable() -> ShortcutError {
    ShortcutError::new("unavailable")
}

/// One non-queuing reservation shared by both privileged operations. The
/// worker also owns it so cancelling the command cannot overlap OS requests.
#[derive(Default)]
pub(super) struct Interactions(Arc<AsyncMutex<()>>);

impl Interactions {
    fn reserve(&self) -> Result<OwnedMutexGuard<()>, ShortcutError> {
        self.0.clone().try_lock_owned().map_err(|_| unavailable())
    }
}

fn relevant(snapshot: &Snapshot) -> bool {
    let globals = snapshot.configuration.bindings();
    snapshot.bindings.iter().any(|binding| {
        matches!(
            globals.get(&binding.target),
            Some(Trigger::ModifierDoubleTap { .. })
        ) && matches!(
            binding.status,
            BindingStatus::PermissionRequired
                | BindingStatus::MonitorUnavailable
                | BindingStatus::Active
        )
    })
}

fn admit<R: Runtime>(app: &AppHandle<R>, focused: bool) -> Result<Snapshot, ShortcutError> {
    if !focused {
        return Err(unavailable());
    }
    let state = state(app)?;
    let service = state.lock().map_err(|_| unavailable())?;
    if !service.session_accepts_input() || service.inner.recording().is_some() {
        return Err(unavailable());
    }
    let current = service.inner.snapshot();
    relevant(&current)
        .then_some(current)
        .ok_or_else(unavailable)
}

fn reserve<R: Runtime>(
    app: &AppHandle<R>,
    is_foreground: impl FnOnce(&AppHandle<R>) -> bool,
) -> Result<OwnedMutexGuard<()>, ShortcutError> {
    let guard = app
        .try_state::<Interactions>()
        .ok_or_else(unavailable)?
        .reserve()?;
    admit(app, is_foreground(app))?;
    Ok(guard)
}

fn interact<R: Runtime, T>(
    app: &AppHandle<R>,
    focused: bool,
    run: impl FnOnce(&Snapshot) -> Result<T, ShortcutError>,
) -> Result<T, ShortcutError> {
    // Repeat admission at the execution boundary. The command could have
    // waited for main or a worker while focus, a lease or bindings changed.
    let current = admit(app, focused)?;
    run(&current)
}

async fn on_main<R: Runtime, T: Send + 'static>(
    app: &AppHandle<R>,
    run: impl FnOnce(&AppHandle<R>) -> Result<T, ShortcutError> + Send + 'static,
) -> Result<T, ShortcutError> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    let main = app.clone();
    app.run_on_main_thread(move || {
        if !sender.is_closed() {
            let _ = sender.send(run(&main));
        }
    })
    .map_err(|_| unavailable())?;
    receiver.await.map_err(|_| unavailable())?
}

pub(super) async fn recheck<R: Runtime>(app: &AppHandle<R>) -> Result<Snapshot, ShortcutError> {
    on_main(app, macos::refresh_monitor).await
}

pub(super) async fn request<R: Runtime>(app: &AppHandle<R>) -> Result<Snapshot, ShortcutError> {
    let guard = Arc::new(reserve(app, foreground)?);
    let keep_alive = Arc::clone(&guard);
    let worker = app.clone();
    request_if_needed(
        || recheck(app),
        move || async move {
            tauri::async_runtime::spawn_blocking(move || {
                let _guard = keep_alive;
                interact(&worker, foreground(&worker), |current| {
                    Ok(permission_required(current) && macos::request_permission())
                })
            })
            .await
            .map_err(|_| unavailable())?
        },
    )
    .await
}

pub(super) async fn open<R: Runtime>(app: &AppHandle<R>) -> Result<SettingsReceipt, ShortcutError> {
    let guard = reserve(app, foreground)?;
    on_main(app, move |main| {
        let _guard = guard;
        interact(main, foreground(main), |_| open_settings(open_native))
    })
    .await
}

#[cfg(target_os = "macos")]
fn open_native(target: &'static str) -> bool {
    use objc2_app_kit::NSWorkspace;
    use objc2_foundation::{NSString, NSURL};
    NSURL::URLWithString(&NSString::from_str(target))
        .is_some_and(|url| NSWorkspace::sharedWorkspace().openURL(&url))
}

#[cfg(not(target_os = "macos"))]
fn open_native(_target: &'static str) -> bool {
    false
}

fn open_settings(
    open: impl FnOnce(&'static str) -> bool,
) -> Result<SettingsReceipt, ShortcutError> {
    open(INPUT_MONITORING_SETTINGS)
        .then_some(SettingsReceipt { opened: true })
        .ok_or_else(unavailable)
}

fn permission_required(snapshot: &Snapshot) -> bool {
    snapshot
        .bindings
        .iter()
        .any(|binding| binding.status == BindingStatus::PermissionRequired)
}

async fn request_if_needed<
    C: Future<Output = Result<Snapshot, ShortcutError>>,
    P: Future<Output = Result<bool, ShortcutError>>,
>(
    mut check: impl FnMut() -> C,
    request: impl FnOnce() -> P,
) -> Result<Snapshot, ShortcutError> {
    let before = check().await?;
    if !permission_required(&before) {
        return Ok(before);
    }
    // A negative receipt does not distinguish cancellation from no prompt.
    // Both receipts require a fresh process check, even if it contradicts them.
    match request().await {
        Ok(true) | Ok(false) => check().await,
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launcher_shortcuts::monitor_exit_tests::monitored_service;

    #[test]
    fn only_main_with_a_current_available_saved_double_tap_can_interact() {
        assert_eq!(authorize_label("main"), Ok(()));
        for label in ["plugin-window-1", "plugin-child-1", "other", ""] {
            assert_eq!(authorize_label(label), Err(unavailable()));
        }
        let app = tauri::test::mock_app();
        let app = app.handle();
        let (state, _directory) = monitored_service(app);
        app.manage(Interactions::default());
        assert!(reserve(app, foreground).is_err()); // No visible main.
        let _guard = reserve(app, |_| true).unwrap();
        let rejected = |focused| {
            let result: Result<(), _> =
                interact(app, focused, |_| panic!("unexpected privileged operation"));
            assert_eq!(result, Err(unavailable()));
        };
        rejected(false);
        state.lock().unwrap().inner.begin_recording(10);
        rejected(true);
        state.lock().unwrap().inner.end_recording();
        let mut snapshot = admit(app, true).unwrap();
        let launcher = snapshot
            .bindings
            .iter_mut()
            .find(|b| b.target == LAUNCHER)
            .unwrap();
        launcher.status = BindingStatus::TargetUnavailable;
        assert!(!relevant(&snapshot));
        snapshot.configuration = Configuration::default();
        snapshot
            .bindings
            .iter_mut()
            .for_each(|b| b.status = BindingStatus::Active);
        assert!(!relevant(&snapshot));
        state.lock().unwrap().stopped = true;
        rejected(true);
    }

    #[tokio::test]
    async fn interactions_exclude_each_other_without_holding_service_state_and_release_on_error() {
        let app = tauri::test::mock_app();
        let app = app.handle();
        let (state, _directory) = monitored_service(app);
        app.manage(Interactions::default());
        state
            .lock()
            .unwrap()
            .inner
            .set_monitor(MonitorStatus::PermissionRequired);
        let start = || reserve(app, |_| true);
        let failed_open = || {
            let _guard = start()?;
            interact(app, true, |_| {
                open_settings(|_| {
                    assert!(state.try_lock().is_ok());
                    assert_eq!(start().unwrap_err(), unavailable());
                    false
                })
            })
        };
        assert_eq!(failed_open(), Err(unavailable()));
        let failed_prompt = async {
            let _guard = start()?;
            request_if_needed(
                || std::future::ready(admit(app, true)),
                || async {
                    interact(app, true, |current| {
                        assert!(permission_required(current));
                        assert!(state.try_lock().is_ok());
                        assert_eq!(start().unwrap_err(), unavailable());
                        Err(unavailable())
                    })
                },
            )
            .await
        }
        .await;
        assert_eq!(failed_prompt, Err(unavailable()));
        let caller = Arc::new(start().unwrap());
        let worker = Arc::clone(&caller);
        drop(caller);
        assert_eq!(start().unwrap_err(), unavailable());
        drop(worker);
        let _guard = start().unwrap();
        assert_eq!(
            interact(app, true, |_| open_settings(|_| true)),
            Ok(SettingsReceipt { opened: true })
        );
    }

    #[tokio::test]
    async fn a_request_is_conditional_and_only_the_new_check_can_confirm_access() {
        use MonitorStatus::*;
        let app = tauri::test::mock_app();
        let (state, _directory) = monitored_service(app.handle());
        for (initial, receipt, observed) in [
            (Active, None, Active),
            (Unavailable, None, Unavailable),
            (PermissionRequired, Some(false), PermissionRequired),
            (PermissionRequired, Some(true), PermissionRequired),
            (PermissionRequired, Some(false), Unavailable),
            (PermissionRequired, Some(true), Active),
        ] {
            let mut samples = [initial, observed].into_iter();
            let mut calls = 0;
            let result = request_if_needed(
                || {
                    let mut service = state.try_lock().unwrap();
                    service.inner.set_monitor(samples.next().unwrap());
                    std::future::ready(Ok(service.inner.snapshot()))
                },
                || {
                    calls += 1;
                    std::future::ready(Ok(receipt.expect("unexpected prompt")))
                },
            )
            .await
            .unwrap();
            assert_eq!(calls, usize::from(receipt.is_some()));
            assert_eq!(samples.len(), 1 - calls);
            let service = state.lock().unwrap();
            assert_eq!(service.inner.monitor_status(), observed);
            assert_eq!(result, service.inner.snapshot());
        }
        let failure = request_if_needed(
            || async { Err(unavailable()) },
            || async { panic!("unsupported platforms must not prompt") },
        )
        .await;
        assert_eq!(failure, Err(unavailable()));
    }

    #[test]
    fn settings_use_only_the_fixed_target_and_return_a_bounded_receipt_or_error() {
        for accepted in [true, false] {
            let result = open_settings(|target| {
                assert_eq!(
                    target,
                    "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent"
                );
                accepted
            });
            if accepted {
                assert_eq!(
                    serde_json::to_value(result.unwrap()).unwrap(),
                    serde_json::json!({"opened":true})
                );
            } else {
                assert_eq!(
                    serde_json::to_value(result.unwrap_err()).unwrap(),
                    serde_json::json!({"code":"unavailable"})
                );
            }
        }
    }
}
