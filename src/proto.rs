use serde::Deserialize;
use serde::Serialize;
use thiserror::Error;

pub const SOCKET_PATH: &str = "/run/hyprstroke/hyprstroke.sock";
pub const OWNER_UID: u32 = 1000;

const MAX_FRAME_LEN: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    KeyPress { code: String },
    KeyRelease { code: String },
}

#[derive(Debug, Error)]
pub enum CodecError {
    #[error("postcard: {0}")]
    Postcard(#[from] postcard::Error),
    #[error("frame length {0} exceeds {MAX_FRAME_LEN}")]
    TooLong(usize),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

pub fn encode(event: &Event) -> Result<Vec<u8>, CodecError> {
    let payload = postcard::to_allocvec(event)?;
    if payload.len() > MAX_FRAME_LEN {
        return Err(CodecError::TooLong(payload.len()));
    }
    let len = u32::try_from(payload.len()).map_err(|_| CodecError::TooLong(payload.len()))?;
    let mut frame = Vec::with_capacity(4 + payload.len());
    frame.extend_from_slice(&len.to_le_bytes());
    frame.extend_from_slice(&payload);
    Ok(frame)
}

pub fn decode(frame: &[u8]) -> Result<Event, CodecError> {
    if frame.len() < 4 {
        return Err(CodecError::Io(std::io::Error::new(
            std::io::ErrorKind::UnexpectedEof,
            "frame shorter than length prefix",
        )));
    }
    let len = u32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]) as usize;
    if len > MAX_FRAME_LEN {
        return Err(CodecError::TooLong(len));
    }
    if frame.len() != 4 + len {
        return Err(CodecError::Io(std::io::Error::new(
            std::io::ErrorKind::UnexpectedEof,
            "frame shorter than declared length",
        )));
    }
    Ok(postcard::from_bytes(&frame[4..])?)
}

pub fn read_frame<R: std::io::Read>(reader: &mut R) -> Result<Option<Event>, CodecError> {
    let mut header = [0u8; 4];
    loop {
        match reader.read(&mut header[..1]) {
            Ok(0) => return Ok(None),
            Ok(1) => break,
            Ok(_) => unreachable!("read into a 1-byte buffer"),
            Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(CodecError::Io(err)),
        }
    }
    reader.read_exact(&mut header[1..])?;
    let len = u32::from_le_bytes(header) as usize;
    if len > MAX_FRAME_LEN {
        return Err(CodecError::TooLong(len));
    }
    let mut payload = vec![0u8; len];
    reader.read_exact(&mut payload)?;
    Ok(Some(postcard::from_bytes(&payload)?))
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn encode_decode_roundtrip() {
        let event = Event::KeyPress {
            code: "KeyA".into(),
        };
        assert_eq!(decode(&encode(&event).unwrap()).unwrap(), event);
    }

    #[test]
    fn key_release_roundtrips() {
        let event = Event::KeyRelease {
            code: "ShiftLeft".into(),
        };
        assert_eq!(decode(&encode(&event).unwrap()).unwrap(), event);
    }

    #[test]
    fn legacy_keypress_frame_still_decodes_as_keypress() {
        let code = "KeyA";
        let mut payload = vec![0u8];
        payload.push(code.len() as u8);
        payload.extend_from_slice(code.as_bytes());
        let mut frame = (payload.len() as u32).to_le_bytes().to_vec();
        frame.extend_from_slice(&payload);
        assert_eq!(
            decode(&frame).unwrap(),
            Event::KeyPress { code: code.into() }
        );
    }

    #[test]
    fn frame_starts_with_little_endian_payload_length() {
        let press = encode(&Event::KeyPress {
            code: "KeyA".into(),
        })
        .unwrap();
        let declared = u32::from_le_bytes([press[0], press[1], press[2], press[3]]) as usize;
        assert_eq!(declared, press.len() - 4);

        let release = encode(&Event::KeyRelease {
            code: "ShiftLeft".into(),
        })
        .unwrap();
        let declared =
            u32::from_le_bytes([release[0], release[1], release[2], release[3]]) as usize;
        assert_eq!(declared, release.len() - 4);
    }

    #[test]
    fn decode_rejects_truncated_header() {
        assert!(decode(&[0, 1, 2]).is_err());
    }

    #[test]
    fn decode_rejects_declared_length_beyond_frame() {
        let mut frame = encode(&Event::KeyPress {
            code: "KeyA".into(),
        })
        .unwrap();
        frame[0] = 0xFF;
        frame[1] = 0xFF;
        assert!(decode(&frame).is_err());
    }

    #[test]
    fn decode_reports_truncation_for_short_frame() {
        let mut frame = encode(&Event::KeyPress {
            code: "KeyA".into(),
        })
        .unwrap();
        frame.pop();
        match decode(&frame) {
            Err(CodecError::Io(err)) => {
                assert_eq!(err.kind(), std::io::ErrorKind::UnexpectedEof)
            }
            other => panic!("expected truncation error, got {other:?}"),
        }
    }

    #[test]
    fn read_frame_returns_none_on_clean_eof() {
        let mut reader = Cursor::new(Vec::new());
        assert!(read_frame(&mut reader).unwrap().is_none());
    }

    #[test]
    fn read_frame_reads_consecutive_frames() {
        let a = Event::KeyPress {
            code: "KeyH".into(),
        };
        let b = Event::KeyRelease {
            code: "Space".into(),
        };
        let mut bytes = encode(&a).unwrap();
        bytes.extend_from_slice(&encode(&b).unwrap());
        let mut reader = Cursor::new(bytes);
        assert_eq!(read_frame(&mut reader).unwrap(), Some(a));
        assert_eq!(read_frame(&mut reader).unwrap(), Some(b));
        assert!(read_frame(&mut reader).unwrap().is_none());
    }
}
