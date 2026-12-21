//! SMAppService is available on macOS 13+. Older systems keep manual launch.
use objc2::{msg_send, runtime::AnyClass, runtime::AnyObject};
use objc2_foundation::{NSBundle, NSError, NSString, NSUserDefaults};
use std::path::{Path, PathBuf};

#[link(name = "ServiceManagement", kind = "framework")]
extern "C" {}

fn should_register(status: isize, completed: bool) -> bool {
    status == 0 && !completed
}

fn installed_bundle(bundle: &Path, executable: &Path, home: Option<&Path>) -> bool {
    let system = Path::new("/Applications/Work Stopwatch.app");
    let user = home.map(|home| home.join("Applications/Work Stopwatch.app"));
    (bundle == system || user.as_deref() == Some(bundle))
        && executable == bundle.join("Contents/MacOS/work-stopwatch")
}

pub fn register_installed_app() -> Result<(), String> {
    if cfg!(debug_assertions) {
        return Ok(());
    }
    let bundle = PathBuf::from(NSBundle::mainBundle().bundlePath().to_string());
    let bundle = bundle.canonicalize().map_err(|e| e.to_string())?;
    let executable = std::env::current_exe()
        .and_then(|path| path.canonicalize())
        .map_err(|e| e.to_string())?;
    let home = std::env::var_os("HOME").map(PathBuf::from);
    if !installed_bundle(&bundle, &executable, home.as_deref()) {
        return Ok(());
    }
    let Some(class) = AnyClass::get(c"SMAppService") else {
        return Err("Automatic login launch requires macOS 13 or later".into());
    };
    let defaults = NSUserDefaults::standardUserDefaults();
    let key = NSString::from_str("LoginItemRegistrationCompleted");
    // Remember success independently of current OS status: removing a login item must
    // not cause the next manual launch to register it again.
    unsafe {
        let service: *mut AnyObject = msg_send![class, mainAppService];
        let status: isize = msg_send![service, status];
        if status == 1 || status == 2 {
            defaults.setBool_forKey(true, &key);
            return Ok(());
        }
        if !should_register(status, defaults.boolForKey(&key)) {
            if status == 3 {
                return Err("Main application service was not found".into());
            }
            return Ok(());
        }
        let mut error: *mut NSError = std::ptr::null_mut();
        let registered: bool = msg_send![service, registerAndReturnError: &mut error];
        if !registered {
            return Err(error.as_ref().map_or_else(
                || "Could not register installed application".into(),
                |error| error.localizedDescription().to_string(),
            ));
        }
    }
    defaults.setBool_forKey(true, &key);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_does_not_override_a_previous_registration_or_os_approval() {
        assert!(should_register(0, false));
        assert!(!should_register(0, true)); // user removed a registered item
        for completed in [false, true] {
            assert!(!should_register(1, completed)); // already enabled
            assert!(!should_register(2, completed)); // denied or awaiting approval
            assert!(!should_register(3, completed)); // service missing
        }
    }

    #[test]
    fn only_real_installed_bundle_locations_are_eligible() {
        let home = Path::new("/Users/test");
        for root in ["/Applications", "/Users/test/Applications"] {
            let bundle = Path::new(root).join("Work Stopwatch.app");
            assert!(installed_bundle(
                &bundle,
                &bundle.join("Contents/MacOS/work-stopwatch"),
                Some(home)
            ));
        }
        for root in [
            "/tmp",
            "/project/src-tauri/target/release/bundle/macos",
            "/Volumes/Installer",
        ] {
            let bundle = Path::new(root).join("Work Stopwatch.app");
            assert!(!installed_bundle(
                &bundle,
                &bundle.join("Contents/MacOS/work-stopwatch"),
                Some(home)
            ));
        }
        assert!(!installed_bundle(
            Path::new("/Applications/Work Stopwatch.app"),
            Path::new("/project/target/debug/work-stopwatch"),
            Some(home)
        ));
    }
}
