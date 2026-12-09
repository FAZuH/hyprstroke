//! Contract tests for the agent-facing text (README, docs, `.agents/skills`).
//!
//! Each test replaces a prose claim that would otherwise drift silently:
//! links, config keys and defaults, shell snippets, test targets and proto states.

use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn root() -> &'static Path {
    Path::new(ROOT)
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel))
        .unwrap_or_else(|err| panic!("read {rel}: {err}"))
}

/// Every markdown file that instructs or informs an agent working in this repo.
fn markdown_files() -> Vec<PathBuf> {
    let mut files = vec![root().join("README.md")];
    for dir in ["docs", ".agents/skills"] {
        let dir = root().join(dir);
        if dir.is_dir() {
            collect_markdown(&dir, &mut files);
        }
    }
    files.retain(|file| file.exists());
    files.sort();
    files
}

fn collect_markdown(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(dir)
        .unwrap_or_else(|err| panic!("read dir {}: {err}", dir.display()));
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_markdown(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            out.push(path);
        }
    }
}

fn relative(path: &Path) -> String {
    path.strip_prefix(root()).unwrap().display().to_string()
}

fn slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter(|ch| ch.is_alphanumeric() || *ch == ' ' || *ch == '-' || *ch == '_')
        .collect::<String>()
        .replace(' ', "-")
}

fn headings(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| line.trim().strip_prefix('#'))
        .map(|heading| slug(heading.trim_start_matches('#')))
        .collect()
}

#[test]
fn markdown_relative_links_resolve() {
    let mut broken = Vec::new();
    for file in markdown_files() {
        let text = std::fs::read_to_string(&file).unwrap();
        let base = file.parent().unwrap();
        for target in link_targets(&text) {
            if target.starts_with("http://")
                || target.starts_with("https://")
                || target.starts_with("mailto:")
            {
                continue;
            }
            let (path, anchor) = match target.split_once('#') {
                Some((path, anchor)) => (path, Some(anchor)),
                None => (target.as_str(), None),
            };
            let resolved = if path.is_empty() {
                file.clone()
            } else {
                base.join(path)
            };
            if !resolved.exists() {
                broken.push(format!("{} -> {target}", relative(&file)));
                continue;
            }
            if let Some(anchor) = anchor
                && resolved.extension().is_some_and(|ext| ext == "md")
            {
                let target_text = std::fs::read_to_string(&resolved).unwrap();
                if !headings(&target_text).contains(anchor) {
                    broken.push(format!("{} -> {target} (missing anchor)", relative(&file)));
                }
            }
        }
    }
    assert!(broken.is_empty(), "broken links:\n{}", broken.join("\n"));
}

fn link_targets(text: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("](") {
        rest = &rest[start + 2..];
        let Some(end) = rest.find(')') else { break };
        let target = rest[..end].trim();
        if !target.is_empty() && !target.starts_with('<') {
            targets.push(target.to_string());
        }
        rest = &rest[end + 1..];
    }
    targets
}

/// Field names of `pub struct <name>` in `src/config.rs`.
fn config_fields(struct_name: &str) -> Vec<String> {
    let source = read("src/config.rs");
    let start = source
        .find(&format!("pub struct {struct_name} {{"))
        .unwrap_or_else(|| panic!("no struct {struct_name}"));
    let body = &source[start..];
    let end = body.find("\n}").unwrap();
    body[..end]
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            let rest = line.strip_prefix("pub ")?;
            rest.split_once(':').map(|(name, _)| name.trim().to_string())
        })
        .collect()
}

fn example_config() -> toml::Value {
    toml::from_str(&read("config.example.toml")).expect("config.example.toml parses")
}

fn default_config() -> toml::Value {
    let text = toml::to_string(&hyprstroke::config::Config::default()).unwrap();
    toml::from_str(&text).unwrap()
}

/// A key counts as documented when the example names it, active or commented:
/// every key is optional, so a commented line is the only way to show some of them.
fn example_mentions(text: &str, field: &str) -> bool {
    text.contains(&format!("[{field}]"))
        || text.lines().any(|line| {
            let line = line.trim_start();
            let line = line.strip_prefix('#').unwrap_or(line).trim_start();
            line.split_once('=')
                .is_some_and(|(key, _)| key.trim() == field)
        })
}

#[test]
fn config_example_covers_every_config_field() {
    let text = read("config.example.toml");
    let mut missing = Vec::new();
    for field in config_fields("Config") {
        if !example_mentions(&text, &field) {
            missing.push(field);
        }
    }
    let colors = text
        .split("[colors]")
        .nth(1)
        .expect("[colors] section in config.example.toml");
    for field in config_fields("Colors") {
        if !example_mentions(colors, &field) {
            missing.push(format!("colors.{field}"));
        }
    }
    assert!(
        missing.is_empty(),
        "config.example.toml is missing: {missing:?}"
    );
}

fn assert_values_match(actual: &toml::Value, expected: &toml::Value, prefix: &str, diffs: &mut Vec<String>) {
    let actual = actual.as_table().unwrap();
    let expected = expected.as_table().unwrap();
    for (key, value) in actual {
        let path = format!("{prefix}{key}");
        match expected.get(key) {
            None => diffs.push(format!("{path}: not a config field")),
            Some(default) => match value {
                toml::Value::Table(_) => assert_values_match(value, default, &format!("{path}."), diffs),
                toml::Value::Float(value) => {
                    let default = default.as_float().unwrap();
                    if (*value - default).abs() > f64::EPSILON {
                        diffs.push(format!("{path}: example {value} != default {default}"));
                    }
                }
                _ => {
                    if value != default {
                        diffs.push(format!("{path}: example {value} != default {default}"));
                    }
                }
            },
        }
    }
}

#[test]
fn config_example_values_match_defaults() {
    let mut diffs = Vec::new();
    assert_values_match(&example_config(), &default_config(), "", &mut diffs);
    assert!(diffs.is_empty(), "config.example.toml drift:\n{}", diffs.join("\n"));
}

#[test]
fn configuration_doc_covers_every_config_field() {
    let doc = read("docs/configuration.md");
    let mut missing = Vec::new();
    for field in config_fields("Config") {
        if field == "colors" {
            continue; // the section is introduced by name; the example lists the colours
        }
        if !doc.contains(&format!("`{field}`")) {
            missing.push(field);
        }
    }
    assert!(
        missing.is_empty(),
        "docs/configuration.md is missing: {missing:?}"
    );
}

fn shell_blocks(text: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut block: Option<String> = None;
    for line in text.lines() {
        if let Some(body) = block.as_mut() {
            if line.trim_start().starts_with("```") {
                blocks.push(std::mem::take(body));
                block = None;
            } else {
                body.push_str(line);
                body.push('\n');
            }
        } else if let Some(lang) = line.trim_start().strip_prefix("```")
            && matches!(lang.trim(), "sh" | "bash" | "shell")
        {
            block = Some(String::new());
        }
    }
    blocks
}

fn has_bash() -> bool {
    Command::new("bash").arg("--version").output().is_ok()
}

#[test]
fn markdown_shell_blocks_parse() {
    if !has_bash() {
        eprintln!("bash not available; skipping");
        return;
    }
    let mut failures = Vec::new();
    for file in markdown_files() {
        let text = std::fs::read_to_string(&file).unwrap();
        for (index, block) in shell_blocks(&text).into_iter().enumerate() {
            let output = Command::new("bash")
                .args(["-n"])
                .arg("-")
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .and_then(|mut child| {
                    use std::io::Write;
                    child.stdin.take().unwrap().write_all(block.as_bytes())?;
                    child.wait_with_output()
                })
                .unwrap();
            if !output.status.success() {
                failures.push(format!(
                    "{} block {index}:\n{}",
                    relative(&file),
                    String::from_utf8_lossy(&output.stderr)
                ));
            }
        }
    }
    assert!(failures.is_empty(), "invalid shell:\n{}", failures.join("\n"));
}

#[test]
fn documented_cargo_test_targets_exist() {
    let mut targets = BTreeSet::new();
    for file in markdown_files() {
        let text = std::fs::read_to_string(&file).unwrap();
        for chunk in text.split("cargo test").skip(1) {
            let words: Vec<&str> = chunk.split_whitespace().collect();
            for pair in words.windows(2) {
                if pair[0] == "--test" {
                    targets.insert(pair[1].trim_matches(|ch: char| !ch.is_alphanumeric() && ch != '_').to_string());
                }
            }
        }
    }
    let mut missing = Vec::new();
    for target in &targets {
        if !root().join("tests").join(format!("{target}.rs")).exists() {
            missing.push(target.clone());
        }
    }
    assert!(
        missing.is_empty(),
        "documented test targets with no file: {missing:?}"
    );
}

/// Proto-state names accepted by `proto_state_from_str` in `src/settings.rs`.
fn proto_states() -> BTreeSet<String> {
    let source = read("src/settings.rs");
    let start = source.find("fn proto_state_from_str").unwrap();
    let body = &source[start..];
    let end = body.find("\n}").unwrap();
    let mut states = BTreeSet::new();
    let mut rest = &body[..end];
    while let Some(open) = rest.find('"') {
        rest = &rest[open + 1..];
        let close = rest.find('"').unwrap();
        states.insert(rest[..close].to_string());
        rest = &rest[close + 1..];
    }
    states
}

#[test]
fn documented_proto_states_exist() {
    let known = proto_states();
    let mut unknown = Vec::new();
    for file in markdown_files() {
        let text = std::fs::read_to_string(&file).unwrap();
        for (index, part) in text.split("HYPRSTROKE_PROTO=").enumerate().skip(1) {
            let value: String = part
                .chars()
                .take_while(|ch| ch.is_alphanumeric() || *ch == '-' || *ch == '_' || *ch == '<' || *ch == '>')
                .collect();
            if value.is_empty() || value.starts_with('<') {
                continue;
            }
            if !known.contains(&value) {
                unknown.push(format!("{} occurrence {index}: {value}", relative(&file)));
            }
        }
    }
    assert!(
        unknown.is_empty(),
        "documented proto states the binary rejects: {unknown:?}\nknown: {known:?}"
    );
}

#[test]
fn agent_text_has_no_stale_source_pins() {
    let hex = |word: &str, min: usize, max: usize| {
        word.len() >= min && word.len() <= max && word.chars().all(|ch| ch.is_ascii_hexdigit())
    };
    let mut pins = Vec::new();
    for file in markdown_files() {
        let text = std::fs::read_to_string(&file).unwrap();
        for (number, line) in text.lines().enumerate() {
            for word in line.split(|ch: char| !ch.is_ascii_alphanumeric()) {
                let provenance_line = {
                    let lower = line.to_lowercase();
                    lower.contains("commit") || lower.contains("hash") || lower.contains("sha")
                };
                let alphabetical = word.chars().any(|ch| ch.is_ascii_alphabetic());
                let is_pin = ((hex(word, 40, 40) || hex(word, 64, 64)) && alphabetical)
                    || (provenance_line && hex(word, 7, 39) && alphabetical);
                if is_pin {
                    pins.push(format!("{}:{}: {word}", relative(&file), number + 1));
                }
            }
        }
    }
    assert!(pins.is_empty(), "source pins in agent text:\n{}", pins.join("\n"));
}

#[test]
fn feature_map_covers_feature_files() {
    let map = read(".agents/skills/verify-hyprstroke/features/README.md");
    let mapped: BTreeSet<String> = link_targets(&map)
        .into_iter()
        .filter(|target| target.ends_with(".md") && !target.contains('#'))
        .collect();
    let mut actual = BTreeSet::new();
    let dir = root().join(".agents/skills/verify-hyprstroke/features");
    if dir.is_dir() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().to_string();
            if name.ends_with(".md") && name != "README.md" {
                actual.insert(name);
            }
        }
    }
    assert_eq!(mapped, actual, "features/README.md must list exactly the feature files");
}

#[test]
fn markdown_references_existing_paths() {
    let mut missing = Vec::new();
    for file in markdown_files() {
        let text = std::fs::read_to_string(&file).unwrap();
        for word in text.split(|ch: char| {
            ch.is_whitespace() || matches!(ch, '`' | '"' | '\'' | '(' | ')' | ',' | ';')
        }) {
            // Repo-relative paths only; bare `.sh` names are checked in
            // `markdown_describes_only_this_repo`.
            let is_script = word.ends_with(".sh") && word.contains('/');
            let is_source = word.ends_with(".rs") && word.contains('/');
            if is_script || is_source {
                let found =
                    file.parent().unwrap().join(word).exists() || root().join(word).exists();
                if !found {
                    missing.push(format!("{} -> {word}", relative(&file)));
                }
            }
        }
    }
    assert!(missing.is_empty(), "markdown points at missing files:\n{}", missing.join("\n"));
}

fn collect_files(dir: &Path, extension: &str, out: &mut Vec<PathBuf>) {
    if !dir.is_dir() {
        return;
    }
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_files(&path, extension, out);
        } else if path.extension().is_some_and(|ext| ext == extension) {
            out.push(path);
        }
    }
}

/// Every shell script in the repo must at least parse. Markdown blocks were
/// already checked; the scripts themselves were not.
#[test]
fn shell_scripts_parse() {
    if !has_bash() {
        eprintln!("bash not available; skipping");
        return;
    }
    let mut scripts = vec![root().join("dev.sh")];
    collect_files(&root().join("dev"), "sh", &mut scripts);
    collect_files(&root().join("scripts"), "sh", &mut scripts);
    scripts.sort();
    let mut failures = Vec::new();
    for script in &scripts {
        let output = Command::new("bash").arg("-n").arg(script).output().unwrap();
        if !output.status.success() {
            failures.push(format!(
                "{}:\n{}",
                relative(script),
                String::from_utf8_lossy(&output.stderr)
            ));
        }
    }
    assert!(failures.is_empty(), "shell syntax errors:\n{}", failures.join("\n"));
}

/// dev.sh is synced project-sync tooling; it must not reference files this
/// repo does not have (a demo tape, a diagrams dir, another binary). A
/// re-sync that brings such references back fails here.
#[test]
fn dev_sh_references_exist_in_this_repo() {
    let text = read("dev.sh");
    assert!(
        !text.contains("tomo"),
        "dev.sh references the tomo binary, which this repo does not build"
    );
    let mut missing = Vec::new();
    for word in text.split(|ch: char| {
        ch.is_whitespace() || matches!(ch, '"' | '\'' | '`' | '(' | ')' | ';' | ',')
    }) {
        if !(word.starts_with("scripts/") || word.starts_with("docs/")) {
            continue;
        }
        // For globs and templated paths, check the longest concrete prefix.
        let concrete: Vec<&str> = word
            .split('/')
            .take_while(|seg| !seg.contains('*') && !seg.contains('$') && !seg.contains('{'))
            .collect();
        if concrete.is_empty() {
            continue;
        }
        let is_glob = concrete.len() < word.split('/').count();
        let path = root().join(concrete.join("/"));
        let ok = if is_glob { path.is_dir() } else { path.exists() };
        if !ok {
            missing.push(format!("dev.sh -> {word}"));
        }
    }
    assert!(
        missing.is_empty(),
        "dev.sh references missing paths:\n{}",
        missing.join("\n")
    );
}

/// Markdown must describe this repo, not the template it was synced from:
/// no `crates/<member>/` workspace layout (this is a single crate) and no
/// named `.sh` file that does not exist here.
#[test]
fn markdown_describes_only_this_repo() {
    let mut problems = Vec::new();
    for file in markdown_files() {
        let text = std::fs::read_to_string(&file).unwrap();
        if text.contains("crates/") {
            problems.push(format!(
                "{} mentions a crates/ workspace layout",
                relative(&file)
            ));
        }
        for word in text.split(|ch: char| {
            ch.is_whitespace() || matches!(ch, '`' | '"' | '\'' | '(' | ')' | ',' | ';')
        }) {
            if word.ends_with(".sh") {
                let found =
                    file.parent().unwrap().join(word).exists() || root().join(word).exists();
                if !found {
                    problems.push(format!("{} -> {word}", relative(&file)));
                }
            }
        }
    }
    assert!(
        problems.is_empty(),
        "docs describe another repo:\n{}",
        problems.join("\n")
    );
}
