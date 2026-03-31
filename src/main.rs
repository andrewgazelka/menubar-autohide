use core_foundation::runloop::CFRunLoop;
use core_graphics::display::{
    CGDisplayRegisterReconfigurationCallback, CGDisplayRemoveReconfigurationCallback,
};
use std::process::Command;

/// Flags from CGDisplayChangeSummaryFlags
const K_CG_DISPLAY_ADD_FLAG: u32 = 1 << 4;
const K_CG_DISPLAY_REMOVE_FLAG: u32 = 1 << 5;
const K_CG_DISPLAY_BEGIN_CONFIGURATION_FLAG: u32 = 1 << 0;

extern "C" fn display_reconfiguration_callback(
    _display: u32,
    flags: u32,
    _user_info: *const std::ffi::c_void,
) {
    // Skip the "begin configuration" pass — wait for the
    // completed pass so we get the final display count.
    if flags & K_CG_DISPLAY_BEGIN_CONFIGURATION_FLAG != 0 {
        return;
    }

    // Only act on add/remove events.
    if flags & (K_CG_DISPLAY_ADD_FLAG | K_CG_DISPLAY_REMOVE_FLAG) == 0 {
        return;
    }

    let displays = match core_graphics::display::CGDisplay::active_displays() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Failed to get active displays: {e}");
            return;
        }
    };

    let has_external = displays.len() > 1;

    let hide = if has_external { "true" } else { "false" };
    let script = format!(
        "tell application \"System Events\" to set autohide menu bar of dock preferences to {hide}"
    );

    println!(
        "{} external display(s) detected → menu bar autohide = {hide}",
        displays.len().saturating_sub(1)
    );

    let result = Command::new("osascript").arg("-e").arg(&script).output();

    match result {
        Ok(out) if !out.status.success() => {
            eprintln!(
                "osascript failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
        Err(e) => eprintln!("Failed to run osascript: {e}"),
        _ => {}
    }
}

fn main() {
    println!("menubar-autohide: watching for display changes…");

    // Set initial state.
    let displays = core_graphics::display::CGDisplay::active_displays().unwrap_or_default();
    let has_external = displays.len() > 1;
    println!(
        "Currently {} display(s). Menu bar autohide = {}",
        displays.len(),
        has_external
    );

    let hide = if has_external { "true" } else { "false" };
    let script = format!(
        "tell application \"System Events\" to set autohide menu bar of dock preferences to {hide}"
    );
    let _ = Command::new("osascript").arg("-e").arg(&script).output();

    // Register callback.
    let result = unsafe {
        CGDisplayRegisterReconfigurationCallback(
            display_reconfiguration_callback,
            std::ptr::null_mut(),
        )
    };

    if result != 0 {
        eprintln!("Failed to register display callback (error {result})");
        std::process::exit(1);
    }

    // Run the Core Foundation run loop to receive callbacks.
    CFRunLoop::run_current();

    // Cleanup (unreachable in practice).
    unsafe {
        CGDisplayRemoveReconfigurationCallback(
            display_reconfiguration_callback,
            std::ptr::null_mut(),
        );
    }
}
