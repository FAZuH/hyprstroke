use std::process::Command;

use hyprstroke::config::WorkspaceMode;

const HYPRCTL: &str = "/usr/bin/hyprctl";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveWorkspace {
    pub id: i32,
    pub name: String,
}

fn parse_id(json: &str) -> Option<i32> {
    let value = json.split_once("\"id\":")?.1.trim_start();
    let end = value
        .find(|c: char| !c.is_ascii_digit() && c != '-')
        .unwrap_or(value.len());
    value[..end].parse().ok()
}

fn parse_name(json: &str) -> Option<String> {
    let value = json.split_once("\"name\":")?.1.trim_start();
    let name = value.strip_prefix('"')?;
    let end = name.find('"')?;
    Some(name[..end].to_owned())
}

pub fn active_workspace() -> Option<ActiveWorkspace> {
    let output = Command::new(HYPRCTL)
        .args(["activeworkspace", "-j"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let json = String::from_utf8_lossy(&output.stdout);
    Some(ActiveWorkspace {
        id: parse_id(&json)?,
        name: parse_name(&json).unwrap_or_default(),
    })
}

pub fn should_show(
    mode: &WorkspaceMode,
    id: Option<i32>,
    ws: &ActiveWorkspace,
    followed: Option<i32>,
) -> bool {
    match mode {
        WorkspaceMode::All => true,
        WorkspaceMode::FollowCurrent => Some(ws.id) == followed,
        WorkspaceMode::Specific => id.map_or(true, |configured| configured == ws.id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ws(id: i32) -> ActiveWorkspace {
        ActiveWorkspace {
            id,
            name: id.to_string(),
        }
    }

    #[test]
    fn all_shows_on_every_workspace() {
        assert!(should_show(&WorkspaceMode::All, None, &ws(11), None));
        assert!(should_show(&WorkspaceMode::All, Some(3), &ws(-99), Some(2)));
    }

    #[test]
    fn follow_current_matches_only_the_pinned_workspace() {
        assert!(should_show(
            &WorkspaceMode::FollowCurrent,
            None,
            &ws(11),
            Some(11)
        ));
        assert!(!should_show(
            &WorkspaceMode::FollowCurrent,
            None,
            &ws(12),
            Some(11)
        ));
    }

    #[test]
    fn follow_current_supports_negative_special_workspaces() {
        assert!(should_show(
            &WorkspaceMode::FollowCurrent,
            None,
            &ws(-99),
            Some(-99)
        ));
        assert!(!should_show(
            &WorkspaceMode::FollowCurrent,
            None,
            &ws(-98),
            Some(-99)
        ));
    }

    #[test]
    fn follow_current_without_a_pinned_workspace_hides() {
        assert!(!should_show(
            &WorkspaceMode::FollowCurrent,
            None,
            &ws(11),
            None
        ));
    }

    #[test]
    fn specific_matches_only_the_configured_id() {
        assert!(should_show(
            &WorkspaceMode::Specific,
            Some(11),
            &ws(11),
            None
        ));
        assert!(!should_show(
            &WorkspaceMode::Specific,
            Some(11),
            &ws(12),
            None
        ));
    }

    #[test]
    fn specific_without_an_id_falls_back_to_all() {
        assert!(should_show(&WorkspaceMode::Specific, None, &ws(-99), None));
        assert!(should_show(
            &WorkspaceMode::Specific,
            None,
            &ws(11),
            Some(42)
        ));
    }

    #[test]
    fn parses_active_workspace_json() {
        let json = r#"{"id":11,"name":"11","class":"","title":""}"#;
        assert_eq!(parse_id(json), Some(11));
        assert_eq!(parse_name(json).as_deref(), Some("11"));
    }

    #[test]
    fn parses_negative_special_workspace_json() {
        let json = r#"{"id":-99,"name":"special:scratchpad","class":"","title":""}"#;
        assert_eq!(parse_id(json), Some(-99));
        assert_eq!(parse_name(json).as_deref(), Some("special:scratchpad"));
    }
}
