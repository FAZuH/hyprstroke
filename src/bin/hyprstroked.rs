use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use hyprstroke::proto::Event;
use hyprstroke::proto::OWNER_UID;
use hyprstroke::proto::SOCKET_PATH;
use hyprstroke::proto::{self};
use tokio::io::AsyncWriteExt;
use tokio::net::UnixListener;
use tokio::net::UnixStream;
use tokio::sync::broadcast;

const QUEUE_CAPACITY: usize = 256;

/// Translates a physical rdev key into the stable wire code the client maps to a label.
fn key_code(key: rdev::Key) -> String {
    format!("{key:?}")
}

fn to_event(event_type: rdev::EventType) -> Option<Event> {
    match event_type {
        rdev::EventType::KeyPress(key) => Some(Event::KeyPress {
            code: key_code(key),
        }),
        rdev::EventType::KeyRelease(key) => Some(Event::KeyRelease {
            code: key_code(key),
        }),
        _ => None,
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if let Some(parent) = Path::new(SOCKET_PATH).parent() {
        std::fs::create_dir_all(parent)?;
    }
    let _ = std::fs::remove_file(SOCKET_PATH);
    let listener = UnixListener::bind(SOCKET_PATH)?;
    std::fs::set_permissions(SOCKET_PATH, std::fs::Permissions::from_mode(0o620))?;

    let (events, _) = broadcast::channel::<Event>(QUEUE_CAPACITY);
    let capture_events = events.clone();

    std::thread::spawn(move || {
        let callback = move |event: rdev::Event| {
            if let Some(tagged) = to_event(event.event_type) {
                let _ = capture_events.send(tagged);
            }
        };
        if let Err(err) = rdev::listen(callback) {
            eprintln!("hyprstroked: rdev listen failed: {err:?}");
        }
    });

    loop {
        let (stream, _) = listener.accept().await?;
        match stream.peer_cred() {
            Ok(cred) if cred.uid() == OWNER_UID => {
                let mut receiver = events.subscribe();
                tokio::spawn(async move {
                    if let Err(err) = serve(stream, &mut receiver).await {
                        eprintln!("hyprstroked: client error: {err}");
                    }
                });
            }
            _ => drop(stream),
        }
    }
}

async fn serve(
    mut stream: UnixStream,
    receiver: &mut broadcast::Receiver<Event>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    loop {
        match receiver.recv().await {
            Ok(event) => {
                let frame = proto::encode(&event)?;
                stream.write_all(&frame).await?;
            }
            Err(broadcast::error::RecvError::Lagged(_)) => break,
            Err(broadcast::error::RecvError::Closed) => break,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_letters_and_specials() {
        assert_eq!(key_code(rdev::Key::KeyA), "KeyA");
        assert_eq!(key_code(rdev::Key::Space), "Space");
        assert_eq!(key_code(rdev::Key::Return), "Return");
    }

    #[test]
    fn translates_modifiers() {
        assert_eq!(key_code(rdev::Key::ShiftLeft), "ShiftLeft");
        assert_eq!(key_code(rdev::Key::MetaRight), "MetaRight");
        assert_eq!(key_code(rdev::Key::ControlLeft), "ControlLeft");
    }

    #[test]
    fn translates_unknown_codes() {
        assert_eq!(key_code(rdev::Key::Unknown(1234)), "Unknown(1234)");
    }

    #[test]
    fn key_press_maps_to_a_key_press_event() {
        assert_eq!(
            to_event(rdev::EventType::KeyPress(rdev::Key::ShiftLeft)),
            Some(Event::KeyPress {
                code: "ShiftLeft".into(),
            })
        );
    }

    #[test]
    fn key_release_maps_to_a_key_release_event() {
        assert_eq!(
            to_event(rdev::EventType::KeyRelease(rdev::Key::ShiftLeft)),
            Some(Event::KeyRelease {
                code: "ShiftLeft".into(),
            })
        );
    }

    #[test]
    fn non_key_events_are_ignored() {
        assert_eq!(
            to_event(rdev::EventType::MouseMove { x: 0.0, y: 0.0 }),
            None
        );
    }
}
