# Wire protocol

The framed event stream between the root daemon and the unprivileged client.

## Sub-features

- `Event::KeyPress` (index 0) and `Event::KeyRelease` (index 1), postcard-encoded.
- 4-byte little-endian length prefix; `MAX_FRAME_LEN` is 64 KiB.
- Socket `/run/hyprstroke/hyprstroke.sock`, `root:hyprstroke` mode `0620`; the daemon
  rejects peers whose uid is not 1000.
- Daemon broadcasts events; client reconnects on disconnect; slow clients drop.
- Old KeyPress-only frames must keep decoding (backward compatibility).

## How to get to it (user POV)

Install both binaries and the systemd unit, start `hyprstroked.service` as root,
then run the client: bubbles appear for every key, and chords complete on release.

## Driving it with the harness

- `cargo test --lib proto::tests` covers roundtrip, legacy frames, truncation and framing.
- Formal codec properties: `cargo test --test formal_state codec`.
- End to end needs root: `systemctl start hyprstroked.service` plus a client run.
  That is a manual step, gated by `sudo -A`; never drive it from an unattended run.

### Observable end state

A `KeyPress` frame written by the daemon decodes on the client and renders a bubble;
a `KeyRelease` completes a chord. Typing still reaches focused apps.

## Gotchas

- `KeyPress` must stay enum index 0 or old daemons break.
- Peer uid is the access boundary, not file permissions alone.
- The daemon runs as root and reads `/dev/input`; the user is never in `input`.
