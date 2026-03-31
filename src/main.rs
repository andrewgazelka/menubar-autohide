use std::process::Command;
use std::thread;
use std::time::Duration;

fn set_autohide(hide: bool) {
    let val = if hide { "true" } else { "false" };
    let script = format!(
        "tell application \"System Events\" to set autohide menu bar of dock preferences to {val}"
    );
    match Command::new("osascript").arg("-e").arg(&script).output() {
        Ok(out) if !out.status.success() => {
            eprintln!("osascript failed: {}", String::from_utf8_lossy(&out.stderr));
        }
        Err(e) => eprintln!("Failed to run osascript: {e}"),
        _ => {}
    }
}

fn display_count() -> usize {
    core_graphics::display::CGDisplay::active_displays()
        .map(|d| d.len())
        .unwrap_or(1)
}

fn main() {
    println!("menubar-autohide: watching for display changes…");

    let mut last_count = display_count();
    let has_external = last_count > 1;
    println!("Currently {last_count} display(s). Menu bar autohide = {has_external}");
    set_autohide(has_external);

    loop {
        thread::sleep(Duration::from_secs(2));
        let count = display_count();
        if count != last_count {
            let has_external = count > 1;
            println!(
                "Display count changed: {last_count} → {count}. Menu bar autohide = {has_external}"
            );
            set_autohide(has_external);
            last_count = count;
        }
    }
}
