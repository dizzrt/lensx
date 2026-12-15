//! macOS listen-only observation. The adapter never reads text, consumes events,
//! synthesizes input, or changes another application's Secure Input state.
use super::*;

#[path = "workspace_session.rs"]
mod workspace_session;
pub(super) use workspace_session::{Interruption, WorkspaceSession};

/// Owned key translations. No Carbon object or pointer crosses a thread boundary.
#[derive(Default, PartialEq, Eq)]
pub(super) struct KeyboardLayout {
    pub(super) labels: BTreeMap<String, String>,
    #[cfg(target_os = "macos")]
    characters: BTreeMap<String, char>,
}

#[cfg(target_os = "macos")]
fn character_key(key: &str) -> bool {
    key.starts_with("Key") || key.starts_with("Digit") || key == "Backquote"
}

#[cfg(target_os = "macos")]
fn single_layout_character(translation: &str) -> Option<char> {
    let character = translation.chars().next()?;
    (translation.encode_utf16().count() == 1 && !character.is_control()).then_some(character)
}

#[cfg(target_os = "macos")]
fn character_allows(modifiers: &[String], character: Option<char>) -> bool {
    let Some(character) = character else {
        return false;
    };
    let semantic = character.to_lowercase().to_string();
    policy().key_aliases.get(&semantic).is_none_or(|key| {
        !policy()
            .reserved_chords
            .iter()
            .any(|reserved| reserved.modifiers == modifiers && &reserved.key == key)
    })
}

impl KeyboardLayout {
    #[cfg(target_os = "macos")]
    fn record(&mut self, key: &str, command: bool, translation: &str) {
        let id = if command {
            format!("cmd:{key}")
        } else {
            key.to_owned()
        };
        if let Some(character) = single_layout_character(translation) {
            self.characters.insert(id.clone(), character);
        }
        let label = translation.to_uppercase();
        if !label.is_empty()
            && label.encode_utf16().count() <= 16
            && !label.chars().any(char::is_control)
        {
            self.labels.insert(id, label);
        }
    }

    #[cfg(target_os = "macos")]
    pub(super) fn allows(&self, trigger: &Trigger) -> bool {
        let Trigger::Chord { modifiers, key } = trigger else {
            return true;
        };
        if !character_key(key) {
            return true;
        }
        let id = if modifiers.iter().any(|m| m == "cmd") {
            format!("cmd:{key}")
        } else {
            key.clone()
        };
        character_allows(modifiers, self.characters.get(&id).copied())
    }

    #[cfg(not(target_os = "macos"))]
    pub(super) fn allows(&self, _trigger: &Trigger) -> bool {
        true
    }
}

#[cfg(all(test, target_os = "macos"))]
#[path = "keyboard_layout_tests.rs"]
mod keyboard_layout_tests;

#[cfg(any(target_os = "macos", test))]
fn wait_for_monitor_poll(
    mut clock: impl FnMut() -> std::time::Duration,
    run_loop: impl FnOnce(std::time::Duration) -> i32,
    sleep: impl FnOnce(std::time::Duration),
) {
    const INTERVAL: std::time::Duration = std::time::Duration::from_millis(10);
    let started = clock();
    // An empty or stopped CFRunLoop returns before its requested timeout. Keep
    // polling bounded in those states without delaying an already elapsed wait.
    run_loop(INTERVAL);
    let remaining = INTERVAL.saturating_sub(clock().saturating_sub(started));
    if !remaining.is_zero() {
        sleep(remaining);
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use std::{
        ffi::c_void,
        ptr,
        time::{Duration, SystemTime},
    };

    type Ref = *const c_void;
    type Event = *mut c_void;
    #[repr(C)]
    struct Timebase {
        numerator: u32,
        denominator: u32,
    }
    unsafe extern "C" {
        fn mach_absolute_time() -> u64;
        fn mach_timebase_info(info: *mut Timebase) -> i32;
    }
    pub fn monotonic_millis() -> u64 {
        static TIMEBASE: std::sync::OnceLock<(u32, u32)> = std::sync::OnceLock::new();
        let (numerator, denominator) = *TIMEBASE.get_or_init(|| {
            let mut info = Timebase {
                numerator: 1,
                denominator: 1,
            };
            unsafe {
                mach_timebase_info(&mut info);
            }
            (info.numerator, info.denominator.max(1))
        });
        ((unsafe { mach_absolute_time() } as u128 * numerator as u128 / denominator as u128)
            / 1_000_000) as u64
    }
    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        pub(super) fn CGPreflightListenEventAccess() -> bool;
        fn CGRequestListenEventAccess() -> bool;
        fn CGEventTapCreate(
            location: u32,
            place: u32,
            options: u32,
            mask: u64,
            callback: unsafe extern "C" fn(Ref, u32, Event, *mut c_void) -> Event,
            context: *mut c_void,
        ) -> Ref;
        fn CGEventTapIsEnabled(tap: Ref) -> bool;
        fn CGEventGetIntegerValueField(event: Event, field: u32) -> i64;
        fn CGEventGetFlags(event: Event) -> u64;
        fn CGEventGetTimestamp(event: Event) -> u64;
        fn CGEventSourceFlagsState(state: i32) -> u64;
        fn CGEventSourceKeyState(state: i32, key: u16) -> bool;
        fn CGEventSourceButtonState(state: i32, button: u32) -> bool;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFRunLoopDefaultMode: Ref;
        fn CFRelease(value: Ref);
        fn CFMachPortInvalidate(port: Ref);
        fn CFMachPortCreateRunLoopSource(allocator: Ref, port: Ref, order: isize) -> Ref;
        fn CFRunLoopGetCurrent() -> Ref;
        fn CFRunLoopAddSource(loop_ref: Ref, source: Ref, mode: Ref);
        fn CFRunLoopRemoveSource(loop_ref: Ref, source: Ref, mode: Ref);
        fn CFRunLoopRunInMode(mode: Ref, seconds: f64, return_after_source: bool) -> i32;
        fn CFDataGetBytePtr(data: Ref) -> *const u8;
    }
    #[link(name = "Carbon", kind = "framework")]
    unsafe extern "C" {
        pub(super) fn IsSecureEventInputEnabled() -> bool;
        fn TISCopyCurrentKeyboardLayoutInputSource() -> Ref;
        fn TISGetInputSourceProperty(source: Ref, property: Ref) -> Ref;
        static kTISPropertyUnicodeKeyLayoutData: Ref;
        fn UCKeyTranslate(
            layout: Ref,
            key: u16,
            action: u16,
            modifiers: u32,
            keyboard: u32,
            options: u32,
            dead_state: *mut u32,
            max_length: u32,
            actual_length: *mut u32,
            chars: *mut u16,
        ) -> i32;
        fn LMGetKbdType() -> u8;
    }

    pub fn request_permission() -> bool {
        // Access can change while the blocking operation is being scheduled.
        unsafe { CGPreflightListenEventAccess() || CGRequestListenEventAccess() }
    }

    fn modifier(code: u16) -> Option<(&'static str, u64)> {
        match code {
            55 => Some(("cmd", 8)),
            54 => Some(("cmd", 16)),
            59 => Some(("ctrl", 1)),
            62 => Some(("ctrl", 0x2000)),
            58 => Some(("option", 32)),
            61 => Some(("option", 64)),
            56 => Some(("shift", 2)),
            60 => Some(("shift", 4)),
            _ => None,
        }
    }

    // Same physical ANSI/native scan-code identity used by global-hotkey and DOM code.
    const KEYS: &[(u16, &str)] = &[
        (0, "KeyA"),
        (1, "KeyS"),
        (2, "KeyD"),
        (3, "KeyF"),
        (4, "KeyH"),
        (5, "KeyG"),
        (6, "KeyZ"),
        (7, "KeyX"),
        (8, "KeyC"),
        (9, "KeyV"),
        (11, "KeyB"),
        (12, "KeyQ"),
        (13, "KeyW"),
        (14, "KeyE"),
        (15, "KeyR"),
        (16, "KeyY"),
        (17, "KeyT"),
        (18, "Digit1"),
        (19, "Digit2"),
        (20, "Digit3"),
        (21, "Digit4"),
        (22, "Digit6"),
        (23, "Digit5"),
        (25, "Digit9"),
        (26, "Digit7"),
        (28, "Digit8"),
        (29, "Digit0"),
        (31, "KeyO"),
        (32, "KeyU"),
        (34, "KeyI"),
        (35, "KeyP"),
        (36, "Enter"),
        (37, "KeyL"),
        (38, "KeyJ"),
        (40, "KeyK"),
        (45, "KeyN"),
        (46, "KeyM"),
        (48, "Tab"),
        (49, "Space"),
        (50, "Backquote"),
        (51, "Backspace"),
        (53, "Escape"),
        (64, "F17"),
        (79, "F18"),
        (80, "F19"),
        (90, "F20"),
        (96, "F5"),
        (97, "F6"),
        (98, "F7"),
        (99, "F3"),
        (100, "F8"),
        (101, "F9"),
        (103, "F11"),
        (105, "F13"),
        (106, "F16"),
        (107, "F14"),
        (109, "F10"),
        (111, "F12"),
        (113, "F15"),
        (114, "Insert"),
        (115, "Home"),
        (116, "PageUp"),
        (117, "Delete"),
        (118, "F4"),
        (119, "End"),
        (120, "F2"),
        (121, "PageDown"),
        (122, "F1"),
        (123, "ArrowLeft"),
        (124, "ArrowRight"),
        (125, "ArrowDown"),
        (126, "ArrowUp"),
    ];

    fn modifiers(flags: u64) -> Vec<String> {
        [
            ("cmd", 1 << 20),
            ("ctrl", 1 << 18),
            ("option", 1 << 19),
            ("shift", 1 << 17),
        ]
        .into_iter()
        .filter(|(_, mask)| flags & mask != 0)
        .map(|(name, _)| name.to_owned())
        .collect()
    }

    pub fn local_trigger(code: u16, flags: u64) -> Option<Trigger> {
        let (_, key) = KEYS.iter().find(|(physical, _)| *physical == code)?;
        let trigger = Trigger::Chord {
            modifiers: modifiers(flags),
            key: (*key).into(),
        }
        .normalized()
        .ok()?;
        layout_allows(&trigger).then_some(trigger)
    }
    pub fn local_key_down(code: u16) -> bool {
        code < 128 && unsafe { CGEventSourceKeyState(0, code) }
    }

    pub(super) fn chord_key_held(trigger: &Trigger) -> bool {
        let Trigger::Chord {
            modifiers: binding,
            key,
        } = trigger
        else {
            return false;
        };
        if !KEYS
            .iter()
            .any(|&(code, name)| name == key && local_key_down(code))
        {
            return false;
        }
        let down = modifiers(unsafe { CGEventSourceFlagsState(0) });
        down.len() == binding.len() && binding.iter().all(|modifier| down.contains(modifier))
    }

    fn with_layout<T>(
        _main: objc2::MainThreadMarker,
        read: impl FnOnce(Ref, u32) -> T,
    ) -> Option<T> {
        unsafe {
            let source = TISCopyCurrentKeyboardLayoutInputSource();
            if source.is_null() {
                return None;
            }
            let data = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData);
            let result = if data.is_null() {
                None
            } else {
                let layout = CFDataGetBytePtr(data);
                (!layout.is_null()).then(|| read(layout.cast(), u32::from(LMGetKbdType())))
            };
            CFRelease(source);
            result
        }
    }

    fn translate(layout: Ref, keyboard: u32, code: u16, command: bool) -> Option<String> {
        let mut dead_state = 0;
        let mut length = 0;
        let mut chars = [0u16; 8];
        let result = unsafe {
            UCKeyTranslate(
                layout,
                code,
                0,
                u32::from(command),
                keyboard,
                1,
                &mut dead_state,
                chars.len() as u32,
                &mut length,
                chars.as_mut_ptr(),
            )
        };
        if result != 0 || length == 0 {
            return None;
        }
        String::from_utf16(chars.get(..length as usize)?).ok()
    }

    // Input admission checks the actual current layout, including Command-layout variants.
    pub(in crate::launcher_shortcuts) fn layout_allows(trigger: &Trigger) -> bool {
        let Trigger::Chord { modifiers, key } = trigger else {
            return true;
        };
        if !character_key(key) {
            return true;
        }
        let Some(main) = objc2::MainThreadMarker::new() else {
            return false;
        };
        let Some(&(code, _)) = KEYS.iter().find(|(_, candidate)| *candidate == key) else {
            return false;
        };
        let command = modifiers.iter().any(|m| m == "cmd");
        let character = with_layout(main, |layout, keyboard| {
            translate(layout, keyboard, code, command).and_then(|s| single_layout_character(&s))
        })
        .flatten();
        character_allows(modifiers, character)
    }

    pub(in crate::launcher_shortcuts) fn current_layout() -> Option<KeyboardLayout> {
        let main = objc2::MainThreadMarker::new()?;
        Some(
            with_layout(main, |layout, keyboard| {
                let mut result = KeyboardLayout::default();
                for &(code, key) in KEYS.iter().filter(|(_, key)| character_key(key)) {
                    for command in [false, true] {
                        if let Some(translation) = translate(layout, keyboard, code, command) {
                            result.record(key, command, &translation);
                        }
                    }
                }
                result
            })
            .unwrap_or_default(),
        )
    }

    struct Context<R: Runtime> {
        app: AppHandle<R>,
        state: State<R>,
        interrupted: bool,
        workspace: WorkspaceSession,
        workspace_epoch: u64,
    }

    fn seed_physical_state(gesture: &mut gesture::Gesture, now: u64) {
        let keys = (0..128u16)
            // Caps Lock is a latched lock state, not a held physical modifier.
            .filter(|key| *key != 57 && unsafe { CGEventSourceKeyState(0, *key) })
            .collect();
        let buttons = (0..32u16)
            .filter(|button| unsafe { CGEventSourceButtonState(0, u32::from(*button)) })
            .collect();
        gesture.synchronize(keys, buttons, now);
    }

    fn input_fact(
        kind: u32,
        code: u16,
        flags: u64,
        repeat: bool,
        button: u16,
        observed_down: bool,
    ) -> gesture::Input {
        match kind {
            12 => {
                if let Some((modifier, mask)) = modifier(code) {
                    if flags & mask != 0 {
                        gesture::Input::ModifierDown {
                            physical: code,
                            modifier,
                            repeat,
                        }
                    } else {
                        gesture::Input::ModifierUp { physical: code }
                    }
                } else if code == 57 {
                    gesture::Input::Interrupt
                } else if (code == 63 && flags & (1 << 23) != 0) || (code != 63 && observed_down) {
                    gesture::Input::KeyDown(code)
                } else {
                    gesture::Input::KeyUp(code)
                }
            }
            10 => gesture::Input::KeyDown(code),
            11 => gesture::Input::KeyUp(code),
            1 | 3 | 25 => gesture::Input::MouseDown(button),
            2 | 4 | 26 => gesture::Input::MouseUp(button),
            22 => gesture::Input::Wheel,
            _ => gesture::Input::PointerMove,
        }
    }

    unsafe extern "C" fn callback<R: Runtime>(
        _proxy: Ref,
        kind: u32,
        event: Event,
        context: *mut c_void,
    ) -> Event {
        // Unwind must never cross the C event-tap ABI. Poisoned state simply disables recognition.
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let context = unsafe { &mut *(context as *mut Context<R>) };
            if context.interrupted {
                return;
            }
            let secure = notifications::observe_secure_input(&context.app, &context.workspace);
            if kind >= u32::MAX - 1
                || !context.workspace.allows(context.workspace_epoch)
                || secure
                || !unsafe { CGPreflightListenEventAccess() }
            {
                context.interrupted = true;
                if let Some(facts) = context.app.try_state::<ShortcutAdmission>() {
                    facts.set_monitor(false);
                }
                let changed = if let Ok(mut service) = context.state.lock() {
                    let now = macos::monotonic_millis();
                    service.gesture.reset(now);
                    service.inner.set_monitor(MonitorStatus::Unavailable)
                } else {
                    false
                };
                if changed {
                    publish_monitor_snapshot(&context.app);
                }
                return;
            }
            let code = unsafe { CGEventGetIntegerValueField(event, 9) } as u16;
            let flags = unsafe { CGEventGetFlags(event) };
            let input = input_fact(
                kind,
                code,
                flags,
                unsafe { CGEventGetIntegerValueField(event, 8) } != 0,
                unsafe { CGEventGetIntegerValueField(event, 3) } as u16,
                kind == 12 && unsafe { CGEventSourceKeyState(0, code) },
            );
            let mut service = match context.state.lock() {
                Ok(service) => service,
                Err(_) => {
                    context.interrupted = true;
                    if let Some(facts) = context.app.try_state::<ShortcutAdmission>() {
                        facts.set_monitor(false);
                    }
                    return;
                }
            };
            if service.stopped
                || service.sleeping
                || !context.workspace.allows(context.workspace_epoch)
            {
                context.interrupted = true;
                service.inner.admission().set_monitor(false);
                service.gesture.reset(macos::monotonic_millis());
                return;
            }
            if service.inner.monitor_status() != MonitorStatus::Active {
                return;
            }
            let now = unsafe { CGEventGetTimestamp(event) } / 1_000_000;
            service.synchronize_recording(macos::monotonic_millis());
            let confirmed = service.gesture.input(input, now);
            let effect = confirmed
                .map(|modifier| {
                    service.inner.trigger(
                        &Trigger::ModifierDoubleTap {
                            modifier: modifier.into(),
                        },
                        now,
                    )
                })
                .unwrap_or(Effect::None);
            let mut cancelled = None;
            if kind == 10 && service.inner.recording().is_some() {
                let modifiers = modifiers(flags);
                if (code == 53 && modifiers.is_empty())
                    || (modifiers == ["cmd"] && matches!(code, 12 | 13))
                {
                    cancelled = service.inner.end_recording();
                    service.gesture.reset(now);
                }
            }
            let effect = service.stamp_passive(effect, context.workspace_epoch);
            drop(service);
            if let Some(lease) = cancelled {
                emit(
                    &context.app,
                    RECORDING,
                    RecordingEvent {
                        lease_id: lease.lease_id,
                        trigger: None,
                        cancelled: true,
                    },
                );
            }
            deliver(&context.app, effect);
        }));
        if outcome.is_err() {
            // Never leave an independent Active fact behind after a callback panic.
            let context = unsafe { &mut *(context as *mut Context<R>) };
            context.interrupted = true;
            if let Some(facts) = context.app.try_state::<ShortcutAdmission>() {
                facts.set_monitor(false);
            }
        }
        event // Every original input is always passed through unchanged.
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn adapter_preserves_physical_sides_and_cancels_other_input_without_characters() {
            for (key, name, flag) in [
                (55, "cmd", 8),
                (54, "cmd", 16),
                (59, "ctrl", 1),
                (62, "ctrl", 0x2000),
                (58, "option", 32),
                (61, "option", 64),
                (56, "shift", 2),
                (60, "shift", 4),
            ] {
                assert_eq!(
                    input_fact(12, key, flag, false, 0, false),
                    gesture::Input::ModifierDown {
                        physical: key,
                        modifier: name,
                        repeat: false
                    }
                );
                assert_eq!(
                    input_fact(12, key, 0, false, 0, false),
                    gesture::Input::ModifierUp { physical: key }
                );
            }
            assert_eq!(
                input_fact(12, 55, 8, true, 0, false),
                gesture::Input::ModifierDown {
                    physical: 55,
                    modifier: "cmd",
                    repeat: true
                }
            );
            assert_eq!(
                input_fact(10, 8, 1 << 20, false, 0, false),
                gesture::Input::KeyDown(8)
            );
            assert_eq!(
                input_fact(11, 8, 1 << 20, false, 0, false),
                gesture::Input::KeyUp(8)
            );
            for (down, up, button) in [(1, 2, 0), (3, 4, 1), (25, 26, 2), (25, 26, 3), (25, 26, 4)]
            {
                assert_eq!(
                    input_fact(down, 0, 0, false, button, false),
                    gesture::Input::MouseDown(button)
                );
                assert_eq!(
                    input_fact(up, 0, 0, false, button, false),
                    gesture::Input::MouseUp(button)
                );
            }
            assert_eq!(input_fact(22, 0, 0, false, 0, false), gesture::Input::Wheel);
            assert_eq!(
                input_fact(5, 0, 0, false, 0, false),
                gesture::Input::PointerMove
            );
            assert_eq!(
                input_fact(12, 57, 0, false, 0, false),
                gesture::Input::Interrupt
            );
        }
        #[test]
        fn every_reserved_chord_cancels_a_pending_double_tap_through_native_facts() {
            for reserved in &policy().reserved_chords {
                let mut gesture = gesture::Gesture::default();
                for (at, kind, flags) in [(0, 12, 8), (100, 12, 0), (200, 12, 8), (300, 12, 0)] {
                    assert_eq!(
                        gesture.input(input_fact(kind, 55, flags, false, 0, false), at),
                        None
                    );
                }
                let code = KEYS.iter().find(|(_, key)| *key == reserved.key).unwrap().0;
                assert_eq!(
                    gesture.input(input_fact(10, code, 0, false, 0, false), 400),
                    None
                );
                assert_eq!(
                    gesture.input(input_fact(11, code, 0, false, 0, false), 450),
                    None
                );
                assert_eq!(gesture.tick(1000), None, "{:?}", reserved);
            }
        }
        #[test]
        fn fn_held_state_blocks_other_double_taps_and_release_recovers_without_caps_lock_latching()
        {
            let mut gesture = gesture::Gesture::default();
            gesture.input(input_fact(12, 63, 1 << 23, false, 0, true), 0);
            gesture.synchronize([63].into(), Default::default(), 10);
            gesture.tick(1000);
            for (at, flags) in [(1100, 8), (1200, 0), (1300, 8), (1400, 0)] {
                assert_eq!(
                    gesture.input(input_fact(12, 55, flags, false, 0, false), at),
                    None
                );
            }
            assert_eq!(gesture.tick(1800), None);
            gesture.input(input_fact(12, 63, 0, false, 0, false), 1900);
            gesture.input(input_fact(12, 57, 1 << 16, false, 0, true), 2000);
            gesture.tick(2301);
            for (at, flags) in [(2400, 8), (2500, 0), (2600, 8), (2700, 0)] {
                assert_eq!(
                    gesture.input(input_fact(12, 55, flags, false, 0, false), at),
                    None
                );
            }
            assert_eq!(gesture.tick(3001), Some("cmd"));
        }
    }

    // Keep the callback allocation alive until the source and tap are retired.
    struct NativeMonitor<R: Runtime> {
        context: Box<Context<R>>,
        loop_ref: Ref, // CFRunLoopGetCurrent is borrowed, never CFRelease'd here.
        mode: Ref,
        workspace: WorkspaceSession,
    }

    impl<R: Runtime> NativeMonitor<R> {
        fn new(app: AppHandle<R>, state: State<R>, workspace: WorkspaceSession) -> Self {
            Self {
                context: Box::new(Context {
                    app,
                    state,
                    interrupted: false,
                    workspace: workspace.clone(),
                    workspace_epoch: workspace.snapshot().epoch,
                }),
                loop_ref: unsafe { CFRunLoopGetCurrent() },
                mode: unsafe { kCFRunLoopDefaultMode },
                workspace,
            }
        }
    }

    impl<R: Runtime> monitor::Backend for NativeMonitor<R> {
        type Tap = Ref;
        type Source = Ref;

        fn create_tap(&mut self) -> Option<Ref> {
            if !self.workspace.allows(self.context.workspace_epoch) {
                return None;
            }
            let mask = [1, 2, 3, 4, 10, 11, 12, 22, 25, 26]
                .into_iter()
                .fold(0u64, |mask, event| mask | (1 << event));
            // Session-level, head insertion, listen-only. Original input is preserved.
            let tap = unsafe {
                CGEventTapCreate(
                    1,
                    0,
                    1,
                    mask,
                    callback::<R>,
                    (&mut *self.context as *mut Context<R>).cast(),
                )
            };
            (!tap.is_null()).then_some(tap)
        }
        fn create_source(&mut self, tap: &Ref) -> Option<Ref> {
            let source = unsafe { CFMachPortCreateRunLoopSource(ptr::null(), *tap, 0) };
            (!source.is_null()).then_some(source)
        }
        fn attach(&mut self, source: &Ref) {
            unsafe {
                CFRunLoopAddSource(self.loop_ref, *source, self.mode);
            }
        }
        fn enabled(&self, tap: &Ref) -> bool {
            self.workspace.allows(self.context.workspace_epoch)
                && unsafe { CGEventTapIsEnabled(*tap) }
        }
        fn invalidate(&mut self, tap: &Ref) {
            unsafe {
                CFMachPortInvalidate(*tap);
            }
        }
        fn remove(&mut self, source: &Ref) {
            unsafe {
                CFRunLoopRemoveSource(self.loop_ref, *source, self.mode);
            }
        }
        fn release_source(&mut self, source: Ref) {
            unsafe {
                CFRelease(source);
            }
        }
        fn release_tap(&mut self, tap: Ref) {
            unsafe {
                CFRelease(tap);
            }
        }
    }

    struct Recognition<'a, R: Runtime> {
        service: &'a mut DesktopService<R>,
        now: u64,
    }
    impl<R: Runtime> monitor::Recognition for Recognition<'_, R> {
        fn revoke(&mut self) {
            // A disabled tap can be replaced in this very poll. Retire its
            // queued gestures even when the final status is Active again.
            if self.service.inner.monitor_status() == MonitorStatus::Active {
                self.service.inner.set_monitor(MonitorStatus::Unavailable);
            }
        }
        fn reset(&mut self) {
            self.service.gesture.reset(self.now);
        }
        fn seed(&mut self) {
            seed_physical_state(&mut self.service.gesture, self.now);
        }
    }

    #[test]
    fn same_poll_replacement_invalidates_queued_double_taps_but_not_chords() {
        let app = tauri::test::mock_app();
        let (state, _dir) =
            crate::launcher_shortcuts::monitor_exit_tests::monitored_service(app.handle());
        let mut service = state.lock().unwrap();
        let queued = service.stamp_passive(Effect::Toggle, 0);
        let chord = service.stamp(Effect::Toggle, 0);
        let mut recognition = Recognition {
            service: &mut service,
            now: 1000,
        };
        monitor::Recognition::revoke(&mut recognition);
        assert!(!service.inner.recovery_available());
        service.inner.set_monitor(MonitorStatus::Active);
        assert!(!service.accepts_effect(&queued));
        assert!(service.accepts_effect(&chord));
        assert!(service.accepts_effect(&service.stamp_passive(Effect::Toggle, 0)));
    }

    pub fn start<R: Runtime>(app: AppHandle<R>, state: State<R>) {
        let workspace = app.state::<WorkspaceSession>().inner().clone();
        notifications::install(&app, &workspace);
        std::thread::spawn(move || {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                observe(&app, &state, workspace);
            }));
            // Native tap cleanup has already completed,
            // including on unwind, before any business-state publication takes a lock.
            finish_observation(&app, &state);
            if outcome.is_err() {
                eprintln!("passive shortcut observer terminated after a Rust panic");
            }
        });
    }

    fn observe<R: Runtime>(app: &AppHandle<R>, state: &State<R>, workspace: WorkspaceSession) {
        let backend = NativeMonitor::new(app.clone(), Arc::clone(state), workspace.clone());
        let mut monitor = monitor::Monitor::new(backend);
        let admission = app
            .try_state::<ShortcutAdmission>()
            .map(|facts| facts.inner().clone());
        let _revoke_on_exit = monitor::OnExit::new(move || {
            if let Some(admission) = admission {
                admission.set_monitor(false);
            }
        });
        let mut epoch = 0;
        let mut wall = SystemTime::now();
        let retry_clock = Instant::now();
        let mut notification_epoch = 0;
        let mut monitor_generation = 0;
        let mut last_layout_check = Instant::now();
        loop {
            // All currently queued source-stamped input is processed before
            // time-only confirmation. A busy source postpones confirmation.
            let mut drained = false;
            for _ in 0..256 {
                if unsafe { CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.0, true) } != 4 {
                    drained = true;
                    break;
                }
            }
            // Busy input postpones quiet confirmation, but cannot postpone
            // permission/stop/interruption retirement and resource cleanup.
            let secure_input = notifications::observe_secure_input(app, &workspace);
            let visible = foreground(&app);
            let mut service = match state.lock() {
                Ok(service) => service,
                Err(_) => break,
            };
            if service.stopped {
                break;
            }
            let now = macos::monotonic_millis();
            let previous_lease = service.inner.recording().cloned();
            service.synchronize_recording(now);
            if !visible {
                service.inner.end_recording();
            }
            let cancelled = previous_lease.filter(|_| service.inner.recording().is_none());
            let elapsed = wall.elapsed().unwrap_or(Duration::from_secs(1));
            wall = SystemTime::now();
            let permitted = unsafe { CGPreflightListenEventAccess() };
            let session = workspace.snapshot();
            let observed_epoch = session.epoch;
            let restart_monitor = monitor.backend().context.interrupted
                || elapsed > Duration::from_millis(500)
                // A foreground recheck can lose and regain authorization
                // between polls. Retire that tap and resample before reuse.
                || monitor_generation != service.inner.monitor_generation()
                || observed_epoch != notification_epoch;
            let facts = monitor::Facts {
                permitted,
                sleeping: service.sleeping
                    || session.interrupted
                    || service.workspace_epoch != observed_epoch,
                configuration_revision: service.inner.configuration_revision(),
                secure_input,
                wanted: service.inner.wants_monitor(),
                interrupted: restart_monitor,
                reset: epoch != service.monitor_epoch || cancelled.is_some(),
                stopped: service.stopped,
            };
            epoch = service.monitor_epoch;
            notification_epoch = observed_epoch;
            monitor.backend_mut().context.interrupted = false;
            monitor.backend_mut().context.workspace_epoch = observed_epoch;
            let previous_status = service.inner.monitor_status();
            let status = monitor.poll(
                facts,
                retry_clock.elapsed(),
                &mut Recognition {
                    service: &mut service,
                    now,
                },
            );
            let status = if workspace.snapshot().epoch == observed_epoch {
                status
            } else {
                MonitorStatus::Unavailable
            };
            service.inner.set_monitor(status);
            let changed = previous_status != status;
            monitor_generation = service.inner.monitor_generation();
            let effect = if drained && status == MonitorStatus::Active {
                service
                    .gesture
                    .tick(now)
                    .map(|modifier| {
                        service.inner.trigger(
                            &Trigger::ModifierDoubleTap {
                                modifier: modifier.into(),
                            },
                            now,
                        )
                    })
                    .unwrap_or(Effect::None)
            } else {
                Effect::None
            };
            let effect = service.stamp_passive(effect, observed_epoch);
            drop(service);
            if last_layout_check.elapsed() >= Duration::from_secs(1) {
                last_layout_check = Instant::now();
                let layout_app = app.clone();
                let layout_state = Arc::clone(&state);
                let _ = app.run_on_main_thread(move || {
                    let Some(layout) = current_layout() else {
                        return;
                    };
                    let (before, after) = if let Ok(mut service) = layout_state.lock() {
                        let before = service.inner.snapshot();
                        service.inner.registry.layout = layout;
                        service.inner.refresh_layout();
                        (before, service.inner.snapshot())
                    } else {
                        return;
                    };
                    if before != after {
                        emit(&layout_app, CHANGED, after);
                        ensure_recovery_visible(&layout_app);
                    }
                });
            }
            if let Some(lease) = cancelled {
                emit(
                    &app,
                    RECORDING,
                    RecordingEvent {
                        lease_id: lease.lease_id,
                        trigger: None,
                        cancelled: true,
                    },
                );
            }
            if changed {
                publish_monitor_snapshot(app);
            }
            deliver(&app, effect);
            publish_failures(&app);
            // Drain queued input before the next timer tick. Equal-time inputs win.
            // Neither the run-loop wait nor its idle fallback holds service state.
            let wait_started = Instant::now();
            wait_for_monitor_poll(
                || wait_started.elapsed(),
                |interval| unsafe {
                    CFRunLoopRunInMode(kCFRunLoopDefaultMode, interval.as_secs_f64(), false)
                },
                std::thread::sleep,
            );
        }
    }
}

#[cfg(target_os = "macos")]
pub(super) use platform::{current_layout, layout_allows};

#[cfg(target_os = "macos")]
#[path = "workspace_notifications.rs"]
mod notifications;
#[cfg(target_os = "macos")]
pub(super) use notifications::{refresh_monitor, refresh_session, stop_workspace};

#[cfg(not(target_os = "macos"))]
pub(super) fn refresh_monitor<R: Runtime>(_app: &AppHandle<R>) -> Result<Snapshot, ShortcutError> {
    Err(ShortcutError::new("unavailable"))
}

#[cfg(not(target_os = "macos"))]
pub(super) fn refresh_session<R: Runtime>(_app: &AppHandle<R>) {}

#[cfg(not(target_os = "macos"))]
pub(super) fn stop_workspace<R: Runtime>(_app: &AppHandle<R>) {}

#[cfg(target_os = "macos")]
pub use platform::{local_key_down, local_trigger, monotonic_millis, request_permission, start};

#[cfg(not(target_os = "macos"))]
pub fn local_trigger(_code: u16, _flags: u64) -> Option<Trigger> {
    None
}
#[cfg(not(target_os = "macos"))]
pub fn local_key_down(_code: u16) -> bool {
    false
}

#[cfg(not(target_os = "macos"))]
pub(super) fn current_layout() -> Option<KeyboardLayout> {
    Some(KeyboardLayout::default())
}

#[cfg(not(target_os = "macos"))]
pub fn monotonic_millis() -> u64 {
    static ORIGIN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    ORIGIN.get_or_init(Instant::now).elapsed().as_millis() as u64
}

#[cfg(not(target_os = "macos"))]
pub fn layout_allows(_trigger: &Trigger) -> bool {
    true
}
#[cfg(not(target_os = "macos"))]
pub fn request_permission() -> bool {
    false
}
#[cfg(not(target_os = "macos"))]
pub fn start<R: Runtime>(app: AppHandle<R>, state: State<R>) {
    std::thread::spawn(move || loop {
        if let Ok(mut service) = state.lock() {
            if service.stopped {
                break;
            }
            let now = macos::monotonic_millis();
            service.inner.expire(now);
            service.inner.set_monitor(MonitorStatus::ObserverStopped);
        }
        publish_failures(&app);
        std::thread::sleep(std::time::Duration::from_millis(25));
    });
}

#[cfg(test)]
mod monitor_poll_tests {
    use super::{gesture, wait_for_monitor_poll};
    use std::{cell::Cell, time::Duration};

    const FINISHED: i32 = 1;
    const STOPPED: i32 = 2;
    const TIMED_OUT: i32 = 3;
    const HANDLED_SOURCE: i32 = 4;

    #[test]
    fn empty_or_early_run_loop_returns_still_wait_for_the_poll_interval() {
        for result in [FINISHED, STOPPED, TIMED_OUT, HANDLED_SOURCE] {
            for elapsed in [0, 3] {
                let clock = Cell::new(Duration::from_millis(100));
                let slept = Cell::new(None);
                wait_for_monitor_poll(
                    || clock.get(),
                    |interval| {
                        assert_eq!(interval, Duration::from_millis(10));
                        clock.set(clock.get() + Duration::from_millis(elapsed));
                        result
                    },
                    |remaining| {
                        slept.set(Some(remaining));
                        clock.set(clock.get() + remaining);
                    },
                );
                assert_eq!(slept.get(), Some(Duration::from_millis(10 - elapsed)));
                assert_eq!(clock.get(), Duration::from_millis(110));
            }
        }
    }

    #[test]
    fn elapsed_run_loop_waits_are_not_delayed_again() {
        for elapsed in [10, 15] {
            let clock = Cell::new(Duration::ZERO);
            wait_for_monitor_poll(
                || clock.get(),
                |_| {
                    clock.set(Duration::from_millis(elapsed));
                    TIMED_OUT
                },
                |_| panic!("an elapsed poll interval must not sleep again"),
            );
            assert_eq!(clock.get(), Duration::from_millis(elapsed));
        }
    }

    #[test]
    fn repeated_source_free_polls_have_a_bounded_cadence() {
        let clock = Cell::new(Duration::ZERO);
        let polls = Cell::new(0);
        let sleeps = Cell::new(0);
        for _ in 0..100 {
            wait_for_monitor_poll(
                || clock.get(),
                |_| {
                    polls.set(polls.get() + 1);
                    FINISHED
                },
                |remaining| {
                    sleeps.set(sleeps.get() + 1);
                    clock.set(clock.get() + remaining);
                },
            );
        }
        assert_eq!(polls.get(), 100);
        assert_eq!(sleeps.get(), 100);
        assert_eq!(clock.get(), Duration::from_secs(1));
    }

    #[test]
    fn input_processed_during_the_wait_still_precedes_quiet_confirmation() {
        let mut gesture = gesture::Gesture::default();
        for at in [0, 200] {
            assert_eq!(
                gesture.input(
                    gesture::Input::ModifierDown {
                        physical: 55,
                        modifier: "cmd",
                        repeat: false,
                    },
                    at,
                ),
                None,
            );
            assert_eq!(
                gesture.input(gesture::Input::ModifierUp { physical: 55 }, at + 100),
                None,
            );
        }
        let clock = Cell::new(Duration::from_millis(595));
        let callbacks = Cell::new(0);
        wait_for_monitor_poll(
            || clock.get(),
            |_| {
                clock.set(Duration::from_millis(600));
                callbacks.set(callbacks.get() + 1);
                assert_eq!(gesture.input(gesture::Input::KeyDown(0), 600), None);
                HANDLED_SOURCE
            },
            |remaining| {
                assert_eq!(callbacks.get(), 1);
                assert_eq!(remaining, Duration::from_millis(5));
                clock.set(clock.get() + remaining);
            },
        );
        assert_eq!(callbacks.get(), 1);
        assert_eq!(gesture.tick(clock.get().as_millis() as u64), None);
    }
}
