//! System tray front: runs inside the overlay process, so the tray and the
//! overlay share one lifecycle. Quit exits the process; starting the overlay
//! (by hand or through the installed user unit) starts the tray with it.

use std::process::Child;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use ksni::TrayMethods;
use ksni::menu::MenuItem;
use ksni::menu::StandardItem;
use tokio::sync::mpsc;

/// One activatable tray menu row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Settings,
    ToggleOverlay,
    Quit,
}

impl MenuAction {
    /// Every action, in menu order.
    pub const ALL: [MenuAction; 3] = [
        MenuAction::Settings,
        MenuAction::ToggleOverlay,
        MenuAction::Quit,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MenuAction::Settings => "Settings",
            MenuAction::ToggleOverlay => "Toggle overlay",
            MenuAction::Quit => "Quit",
        }
    }
}

/// Events the tray backend hands to the run loop.
enum TrayEvent {
    Action(MenuAction),
    HostLost,
}

struct TrayItem {
    tx: mpsc::UnboundedSender<TrayEvent>,
}

impl ksni::Tray for TrayItem {
    fn id(&self) -> String {
        "hyprstroke-tray".into()
    }

    fn title(&self) -> String {
        "hyprstroke".into()
    }

    fn icon_name(&self) -> String {
        "hyprstroke".into()
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        MenuAction::ALL
            .into_iter()
            .map(|action| {
                StandardItem {
                    label: action.label().into(),
                    activate: Box::new(move |item: &mut TrayItem| {
                        let _ = item.tx.send(TrayEvent::Action(action));
                    }),
                    ..Default::default()
                }
                .into()
            })
            .collect()
    }

    fn watcher_offline(&self, _reason: ksni::OfflineReason) -> bool {
        let _ = self.tx.send(TrayEvent::HostLost);
        true
    }
}

/// Run the tray inside the overlay's process. `hidden` is shared with the
/// overlay's visibility watcher: the tray only flips the flag, and the
/// watcher is the single writer of show/hide. Returns nonzero when no status
/// notifier host is available; the overlay keeps running in that case.
pub async fn serve(hidden: Arc<AtomicBool>) -> i32 {
    let (tx, mut rx) = mpsc::unbounded_channel();
    let sni = match (TrayItem { tx }).spawn().await {
        Ok(handle) => handle,
        Err(err) => {
            eprintln!("hyprstroke tray: no system tray host available: {err}");
            return 1;
        }
    };

    let mut settings: Option<Child> = None;
    while let Some(event) = rx.recv().await {
        match event {
            TrayEvent::Action(MenuAction::Settings) => toggle_settings(&mut settings),
            TrayEvent::Action(MenuAction::ToggleOverlay) => {
                hidden.fetch_xor(true, Ordering::Relaxed);
            }
            TrayEvent::Action(MenuAction::Quit) => {
                if let Some(child) = settings.as_mut() {
                    let _ = child.kill();
                    let _ = child.wait();
                }
                sni.shutdown().await;
                std::process::exit(0);
            }
            TrayEvent::HostLost => {
                eprintln!(
                    "hyprstroke tray: warning: the system tray host went away; waiting for it to return"
                );
            }
        }
    }
    sni.shutdown().await;
    0
}

/// Open the settings window, or close the one this tray opened.
fn toggle_settings(settings: &mut Option<Child>) {
    if let Some(child) = settings.as_mut() {
        match child.try_wait() {
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                *settings = None;
            }
            _ => *settings = None,
        }
        return;
    }
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(err) => {
            eprintln!("hyprstroke tray: cannot locate the hyprstroke binary: {err}");
            return;
        }
    };
    match Command::new(exe).arg("settings").spawn() {
        Ok(child) => *settings = Some(child),
        Err(err) => eprintln!("hyprstroke tray: could not open settings: {err}"),
    }
}

/// Ensure the overlay (and its tray) is running through the installed user
/// unit. This backs `hyprstroke tray`.
pub fn start_service() -> i32 {
    let status = Command::new("/usr/bin/systemctl")
        .args(["--user", "start", crate::install::USER_UNIT_NAME])
        .status();
    match status {
        Ok(status) if status.success() => 0,
        Ok(status) => {
            eprintln!(
                "hyprstroke tray: could not start {}: {status}",
                crate::install::USER_UNIT_NAME
            );
            1
        }
        Err(err) => {
            eprintln!("hyprstroke tray: could not run systemctl --user: {err}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_lists_settings_toggle_and_quit() {
        let (tx, _rx) = mpsc::unbounded_channel();
        let item = TrayItem { tx };
        let labels: Vec<String> = ksni::Tray::menu(&item)
            .into_iter()
            .map(|row| match row {
                MenuItem::Standard(item) => item.label,
                other => panic!("expected a standard item, got {other:?}"),
            })
            .collect();
        assert_eq!(labels, ["Settings", "Toggle overlay", "Quit"]);
    }

    #[test]
    fn toggle_overlay_flips_one_shared_flag() {
        let hidden = Arc::new(AtomicBool::new(false));
        hidden.fetch_xor(true, Ordering::Relaxed);
        assert!(hidden.load(Ordering::Relaxed));
        hidden.fetch_xor(true, Ordering::Relaxed);
        assert!(!hidden.load(Ordering::Relaxed));
    }
}
