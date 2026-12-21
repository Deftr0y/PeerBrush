//! Show the recovery choice in this process, including before the editor starts.
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSAlert, NSAlertFirstButtonReturn, NSApplication, NSApplicationActivationPolicy,
};
use objc2_foundation::NSString;

pub(crate) fn confirm(version: &str, quitting: bool) -> Result<bool, String> {
    let mtm = MainThreadMarker::new().ok_or("Recovery needs the main application thread")?;
    objc2::rc::autoreleasepool(|_| {
        let app = NSApplication::sharedApplication(mtm);
        let policy = app.activationPolicy();
        let temporary_policy = policy == NSApplicationActivationPolicy::Prohibited;
        if temporary_policy && !app.setActivationPolicy(NSApplicationActivationPolicy::Regular) {
            return Err("Could not show the recovery choice".into());
        }
        // Startup recovery precedes the editor event loop. A modal session
        // does not perform NSApplication.run's normal launch initialization.
        if !app.isRunning() {
            app.finishLaunching();
        }
        let alert = NSAlert::new(mtm);
        alert.setMessageText(&NSString::from_str("PeerBrush update recovery"));
        alert.setInformativeText(&NSString::from_str(&format!(
            "PeerBrush could not confirm that the update finished. Open the last-working version ({version}) with separate settings? The original settings stay protected."
        )));
        let action = if quitting {
            "Open recovery and quit this editor"
        } else {
            "Open recovery workspace"
        };
        let _ = alert.addButtonWithTitle(&NSString::from_str(action));
        let _ = alert.addButtonWithTitle(&NSString::from_str("Cancel"));
        let accepted = alert.runModal() == NSAlertFirstButtonReturn;
        if temporary_policy {
            app.setActivationPolicy(policy);
        }
        Ok(accepted)
    })
}
