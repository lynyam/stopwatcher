//! macOS notifications remain on the main run loop. See README for delivery limits.
use crate::foreground::{self, ReturnGate};
use crate::store::Store;
use std::{
    cell::RefCell,
    ffi::{c_char, c_void},
    ptr,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{Emitter, Manager};
type Ref = *const c_void;
type Port = *mut c_void;
type NotificationCallback = unsafe extern "C" fn(Ref, Port, Ref, Ref, Ref);
type PowerCallback = unsafe extern "C" fn(Port, u32, u32, Port);
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFNotificationCenterGetDistributedCenter() -> Ref;
    fn CFNotificationCenterAddObserver(
        center: Ref,
        observer: Ref,
        callback: NotificationCallback,
        name: Ref,
        object: Ref,
        behavior: isize,
    );
    fn CFNotificationCenterRemoveEveryObserver(center: Ref, observer: Ref);
    fn CFStringCreateWithCString(allocator: Ref, text: *const c_char, encoding: u32) -> Ref;
    fn CFRelease(value: Ref);
    fn CFDictionaryGetValue(dictionary: Ref, key: Ref) -> Ref;
    fn CFBooleanGetValue(value: Ref) -> bool;
    fn CFRunLoopGetMain() -> Ref;
    fn CFRunLoopAddSource(run_loop: Ref, source: Ref, mode: Ref);
    fn CFRunLoopRemoveSource(run_loop: Ref, source: Ref, mode: Ref);
    static kCFRunLoopCommonModes: Ref;
}
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGSessionCopyCurrentDictionary() -> Ref;
}
#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IORegisterForSystemPower(
        context: Port,
        port: *mut Port,
        callback: PowerCallback,
        notifier: *mut u32,
    ) -> u32;
    fn IONotificationPortGetRunLoopSource(port: Port) -> Ref;
    fn IODeregisterForSystemPower(notifier: *mut u32) -> i32;
    fn IOServiceClose(connection: u32) -> i32;
    fn IONotificationPortDestroy(port: Port);
    fn IOAllowPowerChange(connection: u32, notification: isize) -> i32;
}
const CAN_SLEEP: u32 = 0xe0000270;
const WILL_SLEEP: u32 = 0xe0000280;
const HAS_POWERED_ON: u32 = 0xe0000300;
struct Context {
    app: tauri::AppHandle,
    connection: u32,
    foreground: RefCell<ReturnGate>,
    locked: std::cell::Cell<bool>,
}
struct Monitor {
    context: Box<Context>,
    port: Port,
    notifier: u32,
}
// Registration, callbacks, and destruction all occur on Tauri's main thread.
// No raw pointers are shared with worker threads, and the Box stays at a stable address.
thread_local! { static MONITOR: RefCell<Option<Monitor>> = const { RefCell::new(None) }; }
fn timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
fn publish(context: &Context, reason: Option<&str>, received_at: u64) {
    let result = context
        .app
        .state::<Mutex<Store>>()
        .lock()
        .map_err(|e| e.to_string())
        .and_then(|mut store| match reason {
            Some(reason) => store.automatic_stop(reason, received_at),
            None => store.snapshot(),
        });
    // Persistence above is synchronous; React delivery is only a UI convenience.
    // Polling/load also reads the same authoritative snapshot if the webview missed this event.
    match result {
        Ok(snapshot) => {
            let _ = context.app.emit("stopwatch-changed", snapshot);
        }
        Err(error) => {
            let _ = context.app.emit("stopwatch-read-error", error);
        }
    }
}
unsafe extern "C" fn locked(_: Ref, observer: Port, _: Ref, _: Ref, _: Ref) {
    let received_at = timestamp();
    let context = &*(observer as *const Context);
    context.locked.set(true);
    context.foreground.borrow_mut().leave();
    publish(context, Some("lock"), received_at);
}
unsafe extern "C" fn unlocked(_: Ref, observer: Port, _: Ref, _: Ref, _: Ref) {
    let received_at = timestamp();
    let context = &*(observer as *const Context);
    context.locked.set(false);
    present_return(context, false);
    publish(context, None, received_at);
}
fn present_return(context: &Context, locked: bool) {
    if context.foreground.borrow_mut().returned(locked) {
        foreground::show(&context.app);
    }
}

// The lock flag in the session dictionary, like the existing screen notifications,
// is undocumented. Query at startup/wake to cover a lock predating registration
// or a lock notification queued behind power-on. Missing session means defer.
unsafe fn session_locked() -> bool {
    let session = CGSessionCopyCurrentDictionary();
    if session.is_null() {
        return true;
    }
    let key = CFStringCreateWithCString(
        ptr::null(),
        c"CGSSessionScreenIsLocked".as_ptr(),
        0x08000100,
    );
    if key.is_null() {
        CFRelease(session);
        return true;
    }
    let value = CFDictionaryGetValue(session, key);
    let locked = !value.is_null() && CFBooleanGetValue(value);
    CFRelease(key);
    CFRelease(session);
    locked
}
unsafe extern "C" fn power(context: Port, _: u32, message: u32, argument: Port) {
    let received_at = timestamp();
    let context = &*(context as *const Context);
    match message {
        WILL_SLEEP => {
            context.foreground.borrow_mut().leave();
            publish(context, Some("sleep"), received_at);
            // Acknowledge only after the serialized atomic write has finished/failed.
            // IOKit allows up to 30 seconds; failed/hung storage cannot be guaranteed.
            IOAllowPowerChange(context.connection, argument as isize);
        }
        CAN_SLEEP => {
            IOAllowPowerChange(context.connection, argument as isize);
        }
        HAS_POWERED_ON => {
            present_return(context, context.locked.get() || session_locked());
            publish(context, None, received_at);
        }
        _ => {}
    }
}
impl Monitor {
    unsafe fn new(app: tauri::AppHandle) -> Result<Self, String> {
        let mut monitor = Self {
            context: Box::new(Context {
                app,
                connection: 0,
                foreground: RefCell::new(ReturnGate::default()),
                locked: std::cell::Cell::new(session_locked()),
            }),
            port: ptr::null_mut(),
            notifier: 0,
        };
        if monitor.context.locked.get() {
            monitor.context.foreground.borrow_mut().leave();
        }
        let observer = (&mut *monitor.context as *mut Context).cast::<c_void>();
        monitor.context.connection =
            IORegisterForSystemPower(observer, &mut monitor.port, power, &mut monitor.notifier);
        if monitor.context.connection == 0 {
            return Err("Could not register macOS sleep notifications".into());
        }
        let source = IONotificationPortGetRunLoopSource(monitor.port);
        if source.is_null() {
            return Err("Missing macOS power notification run-loop source".into());
        }
        CFRunLoopAddSource(CFRunLoopGetMain(), source, kCFRunLoopCommonModes);
        for (name, callback) in [
            (c"com.apple.screenIsLocked", locked as NotificationCallback),
            (
                c"com.apple.screenIsUnlocked",
                unlocked as NotificationCallback,
            ),
        ] {
            let name = CFStringCreateWithCString(ptr::null(), name.as_ptr(), 0x08000100);
            if name.is_null() {
                return Err("Could not create macOS lock notification name".into());
            }
            // DeliverImmediately=4 means delivery continues while the app is in the background.
            CFNotificationCenterAddObserver(
                CFNotificationCenterGetDistributedCenter(),
                observer,
                callback,
                name,
                ptr::null(),
                4,
            );
            CFRelease(name);
        }
        Ok(monitor)
    }
}
impl Drop for Monitor {
    fn drop(&mut self) {
        unsafe {
            CFNotificationCenterRemoveEveryObserver(
                CFNotificationCenterGetDistributedCenter(),
                (&*self.context as *const Context).cast(),
            );
            if !self.port.is_null() {
                let source = IONotificationPortGetRunLoopSource(self.port);
                if !source.is_null() {
                    CFRunLoopRemoveSource(CFRunLoopGetMain(), source, kCFRunLoopCommonModes);
                }
            }
            if self.notifier != 0 {
                IODeregisterForSystemPower(&mut self.notifier);
            }
            if self.context.connection != 0 {
                IOServiceClose(self.context.connection);
            }
            if !self.port.is_null() {
                IONotificationPortDestroy(self.port);
            }
        }
    }
}
pub fn start(app: tauri::AppHandle) -> Result<(), String> {
    MONITOR.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            *slot = Some(unsafe { Monitor::new(app)? });
        }
        Ok(())
    })
}
pub fn stop() {
    MONITOR.with(|slot| {
        slot.borrow_mut().take();
    });
}
