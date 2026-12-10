//! System tray front (`hyprstroke tray`): a StatusNotifierItem whose menu
//! opens the settings window or quits the tray process.

use std::process::Command;

use ksni::TrayMethods;
use ksni::menu::MenuItem;
use ksni::menu::StandardItem;

/// One activatable tray menu row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    OpenSettings,
    Quit,
}

impl MenuAction {
    /// Every action, in menu order.
    pub const ALL: [MenuAction; 2] = [MenuAction::OpenSettings, MenuAction::Quit];

    pub fn label(self) -> &'static str {
        match self {
            MenuAction::OpenSettings => "Open settings",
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
    tx: tokio::sync::mpsc::UnboundedSender<TrayEvent>,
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

/// Run the tray process. Returns the process exit code: nonzero when no
/// StatusNotifierItem host is available.
pub fn run() -> i32 {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(err) => {
            eprintln!("hyprstroke tray: could not start the async runtime: {err}");
            return 1;
        }
    };
    runtime.block_on(run_async())
}

async fn run_async() -> i32 {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let handle = match (TrayItem { tx }).spawn().await {
        Ok(handle) => handle,
        Err(err) => {
            eprintln!("hyprstroke tray: no system tray host available: {err}");
            return 1;
        }
    };

    while let Some(event) = rx.recv().await {
        match event {
            TrayEvent::Action(MenuAction::OpenSettings) => open_settings(),
            TrayEvent::Action(MenuAction::Quit) => break,
            TrayEvent::HostLost => {
                eprintln!(
                    "hyprstroke tray: warning: the system tray host went away; waiting for it to return"
                );
            }
        }
    }
    handle.shutdown().await;
    0
}

/// Open the settings window as a sibling process of the running binary.
fn open_settings() {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(err) => {
            eprintln!("hyprstroke tray: cannot locate the hyprstroke binary: {err}");
            return;
        }
    };
    match Command::new(exe).arg("settings").spawn() {
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
        Err(err) => eprintln!("hyprstroke tray: could not open settings: {err}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_lists_settings_then_quit() {
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let item = TrayItem { tx };
        let labels: Vec<String> = ksni::Tray::menu(&item)
            .into_iter()
            .map(|row| match row {
                MenuItem::Standard(item) => item.label,
                other => panic!("expected a standard item, got {other:?}"),
            })
            .collect();
        assert_eq!(labels, ["Open settings", "Quit"]);
    }
}
