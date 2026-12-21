//! Load a pinned external Sparkle framework without starting any update operation.
#[cfg(target_os = "macos")]
#[path = "../src/sparkle/macos/recovery_dialog.rs"]
mod recovery_dialog;

#[cfg(not(target_os = "macos"))]
fn main() {
    println!("Sparkle native preparation requires macOS 12+");
}

#[cfg(target_os = "macos")]
fn main() {
    use peerbrush::sparkle::{macos, Configuration};
    let path = std::path::PathBuf::from(
        std::env::args_os()
            .nth(1)
            .expect("external verified framework path"),
    );
    if path == std::path::Path::new("--recovery-dialog") {
        assert_eq!(
            std::env::var("RUNNER_ENVIRONMENT").as_deref(),
            Ok("github-hosted")
        );
        let accepted = recovery_dialog::confirm("0.29.99", false).unwrap();
        println!("{}", if accepted { "open" } else { "cancel" });
        return;
    }
    if path == std::path::Path::new("--health-editor") {
        macos::exercise_health_editor().expect("isolated editor must render and close cleanly");
        println!("Isolated replacement editor rendered a native framebuffer and exited cleanly.");
        return;
    }
    objc2::rc::autoreleasepool(|_| {
        let mut blocked = Configuration {
            enabled: true,
            ..Default::default()
        };
        assert!(
            macos::probe(&path, &blocked).is_err(),
            "activation must fail before code load"
        );
        blocked.enabled = false;
        blocked.automatic_installation = true;
        assert!(
            macos::probe(&path, &blocked).is_err(),
            "installation must fail before code load"
        );
        let probe =
            if std::env::args_os().nth(2).as_deref() == Some(std::ffi::OsStr::new("--bundled")) {
                macos::probe_bundled(&path, &Configuration::default())
            } else {
                macos::probe(&path, &Configuration::default())
            }
            .expect("pinned native Sparkle preparation");
        probe.assert_disabled();
        probe.assert_application_guards();
        println!("Verified Sparkle 2.10.0 loaded; native controller created without starting; checks and relaunch vetoed; no feed/key/install configured");
    });
}
