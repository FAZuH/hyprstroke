use std::process::Command;

const HYPRCTL: &str = "/usr/bin/hyprctl";
const FALLBACK_ORIGIN: (f32, f32) = (332.0, -68.0);
const FALLBACK_SCALE: f32 = 1.25;
const FALLBACK_SIZE: (f32, f32) = (1536.0, 960.0);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Monitor {
    origin: (f32, f32),
    size: (f32, f32),
    scale: f32,
}

impl Monitor {
    fn logical_size(&self) -> (f32, f32) {
        (self.size.0 / self.scale, self.size.1 / self.scale)
    }

    fn contains(&self, point: (f32, f32)) -> bool {
        point.0 >= self.origin.0
            && point.0 < self.origin.0 + self.size.0
            && point.1 >= self.origin.1
            && point.1 < self.origin.1 + self.size.1
    }

    fn local_cursor(&self, point: (f32, f32)) -> (f32, f32) {
        (
            (point.0 - self.origin.0) / self.scale,
            (point.1 - self.origin.1) / self.scale,
        )
    }
}

fn hyprctl(args: &[&str]) -> Option<String> {
    let output = Command::new(HYPRCTL).args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

fn number_after(line: &str, marker: &str) -> Option<f32> {
    line.split_once(marker)?
        .1
        .trim()
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

fn parse_pair(text: &str, separator: char) -> Option<(f32, f32)> {
    let (a, b) = text.split_once(separator)?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

fn parse_monitor_scale(text: &str) -> Option<f32> {
    text.lines().find_map(|line| number_after(line, "scale:"))
}

fn parse_monitor_origin(text: &str) -> Option<(f32, f32)> {
    text.lines()
        .find_map(|line| parse_pair(line.split_once(" at ")?.1, 'x'))
}

fn parse_monitor_size(text: &str) -> Option<(f32, f32)> {
    text.lines().find_map(|line| {
        let dims = line.split_whitespace().next()?;
        parse_pair(dims.split('@').next()?, 'x')
    })
}

fn parse_monitors(text: &str) -> Vec<Monitor> {
    let mut blocks: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with("Monitor ") && line.contains("(ID ") {
            blocks.push(line.to_owned());
        } else if let Some(block) = blocks.last_mut() {
            block.push('\n');
            block.push_str(line);
        }
    }
    blocks
        .iter()
        .filter_map(|block| {
            Some(Monitor {
                origin: parse_monitor_origin(block)?,
                size: parse_monitor_size(block)?,
                scale: parse_monitor_scale(block).unwrap_or(FALLBACK_SCALE),
            })
        })
        .collect()
}

fn fallback_monitor(monitors: &[Monitor]) -> Monitor {
    monitors.first().copied().unwrap_or(Monitor {
        origin: FALLBACK_ORIGIN,
        size: FALLBACK_SIZE,
        scale: FALLBACK_SCALE,
    })
}

fn select_monitor(monitors: &[Monitor], cursor: (f32, f32)) -> Monitor {
    monitors
        .iter()
        .find(|monitor| monitor.contains(cursor))
        .copied()
        .unwrap_or_else(|| fallback_monitor(monitors))
}

fn read_monitors() -> Vec<Monitor> {
    hyprctl(&["monitors"])
        .map(|text| parse_monitors(&text))
        .unwrap_or_default()
}

fn read_cursor() -> Option<(f32, f32)> {
    let text = hyprctl(&["cursorpos"])?;
    parse_pair(text.trim(), ',')
}

fn cursor_monitor(monitors: &[Monitor]) -> Monitor {
    match read_cursor() {
        Some(cursor) => select_monitor(monitors, cursor),
        None => fallback_monitor(monitors),
    }
}

/// Monitor origin in global physical pixels and display scale, read from hyprctl.
pub fn monitor() -> Option<((f32, f32), f32)> {
    let monitors = read_monitors();
    if monitors.is_empty() {
        return None;
    }
    let selected = cursor_monitor(&monitors);
    Some((selected.origin, selected.scale))
}

pub fn screen_size() -> (f32, f32) {
    let monitors = read_monitors();
    if monitors.is_empty() {
        return FALLBACK_SIZE;
    }
    cursor_monitor(&monitors).logical_size()
}

/// Global physical cursor pixels converted to local logical points.
pub fn local_cursor() -> Option<(f32, f32)> {
    let cursor = read_cursor()?;
    let monitors = read_monitors();
    Some(select_monitor(&monitors, cursor).local_cursor(cursor))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONITORS: &str =
        "Monitor eDP-1 (ID 0):\n\t1920x1200@59.99900 at 332x-68\n\tscale: 1.25\n";

    const TWO_MONITORS: &str = concat!(
        "Monitor eDP-1 (ID 0):\n",
        "\t1920x1200@59.99900 at 332x-68\n",
        "\tscale: 1.25\n",
        "Monitor HDMI-A-1 (ID 1):\n",
        "\t1920x1080@144.00000 at 1868x-68\n",
        "\tscale: 1\n",
    );

    #[test]
    fn parses_pair_with_negative_second_value() {
        assert_eq!(parse_pair("332x-68", 'x'), Some((332.0, -68.0)));
        assert_eq!(parse_pair("1303, 475", ','), Some((1303.0, 475.0)));
        assert_eq!(parse_pair("nope", 'x'), None);
    }

    #[test]
    fn parses_real_monitor_output() {
        assert_eq!(parse_monitor_origin(MONITORS), Some((332.0, -68.0)));
        assert_eq!(parse_monitor_scale(MONITORS), Some(1.25));
        assert_eq!(parse_monitor_size(MONITORS), Some((1920.0, 1200.0)));
    }

    #[test]
    fn screen_size_applies_the_monitor_scale() {
        let scale = parse_monitor_scale(MONITORS).unwrap();
        let (w, h) = parse_monitor_size(MONITORS).unwrap();
        assert_eq!((w / scale, h / scale), (1536.0, 960.0));
    }

    #[test]
    fn cursor_conversion_uses_origin_and_scale() {
        let (x, y) = parse_pair("1303, 475", ',').unwrap();
        let (origin, scale) = (parse_monitor_origin(MONITORS).unwrap(), 1.25);
        assert_eq!(
            ((x - origin.0) / scale, (y - origin.1) / scale),
            (776.8, 434.4)
        );
    }

    #[test]
    fn selects_monitor_under_cursor_not_first() {
        let monitors = parse_monitors(TWO_MONITORS);
        let selected = select_monitor(&monitors, (2934.0, 657.0));
        assert_eq!(
            (selected.origin, selected.size, selected.scale),
            ((1868.0, -68.0), (1920.0, 1080.0), 1.0),
            "cursor is on HDMI-A-1, not the first monitor"
        );
        assert_eq!(
            selected.logical_size(),
            (1920.0, 1080.0),
            "screen size must come from the cursor's monitor"
        );
    }

    #[test]
    fn local_cursor_uses_selected_monitor() {
        let monitors = parse_monitors(TWO_MONITORS);
        let selected = select_monitor(&monitors, (2934.0, 657.0));
        assert_eq!(selected.local_cursor((2934.0, 657.0)), (1066.0, 725.0));
    }

    #[test]
    fn single_monitor_unchanged() {
        let monitors = parse_monitors(MONITORS);
        let selected = select_monitor(&monitors, (1303.0, 475.0));
        assert_eq!(selected.logical_size(), (1536.0, 960.0));
        assert_eq!(selected.local_cursor((1303.0, 475.0)), (776.8, 434.4));
    }

    #[test]
    fn falls_back_to_first_monitor_when_cursor_is_outside_all() {
        let monitors = parse_monitors(TWO_MONITORS);
        let selected = select_monitor(&monitors, (5000.0, 5000.0));
        assert_eq!(selected.origin, (332.0, -68.0));
        assert_eq!(selected.logical_size(), (1536.0, 960.0));
    }

    #[test]
    fn falls_back_to_constants_when_no_monitor_was_parsed() {
        let selected = select_monitor(&[], (2934.0, 657.0));
        assert_eq!(selected.origin, FALLBACK_ORIGIN);
        assert_eq!(selected.scale, FALLBACK_SCALE);
    }
}
