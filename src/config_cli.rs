//! `hyprstroke config`: read and write `config.toml` as key/value pairs.

use std::io::Write;
use std::path::Path;

use thiserror::Error;

use crate::config::Config;
use crate::config::ConfigError;
use crate::config::KEYS;
use crate::config::KeyError;
use crate::config::format_float;
use crate::config::lookup;

pub const HELP: &str = "\
usage: hyprstroke config <COMMAND>

Read and write config.toml as key/value pairs.

Commands:
  get <key>          print one effective value
  set <key> <value>  change one value and save it to config.toml
  list [--json]      print every key with its effective value
  dump               print the effective config as TOML

Keys are the config.toml names, with dots for nested tables
(for example `colors.background`); `hyprstroke config list` prints them all.
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Get { key: String },
    Set { key: String, value: String },
    List { json: bool },
    Dump,
}

/// Parses the arguments after the programme name, including the leading
/// `config`. `Ok(None)` means help was requested.
pub fn parse(args: &[String]) -> Result<Option<Command>, String> {
    let rest = match args.split_first() {
        Some((first, rest)) if first == "config" => rest,
        Some((first, _)) => return Err(format!("unknown command {first:?}")),
        None => return Ok(None),
    };
    if rest.iter().any(|arg| arg == "-h" || arg == "--help") {
        return Ok(None);
    }
    let Some(name) = rest.first() else {
        return Ok(None);
    };
    let extra = |count: usize| -> Result<(), String> {
        match rest.get(count) {
            Some(arg) => Err(format!("unexpected argument {arg:?}")),
            None => Ok(()),
        }
    };
    match name.as_str() {
        "get" => {
            let key = rest.get(1).ok_or_else(|| "get needs a key".to_owned())?;
            extra(2)?;
            Ok(Some(Command::Get { key: key.clone() }))
        }
        "set" => {
            let key = rest
                .get(1)
                .ok_or_else(|| "set needs a key and a value".to_owned())?;
            let value = rest
                .get(2)
                .ok_or_else(|| "set needs a key and a value".to_owned())?;
            extra(3)?;
            Ok(Some(Command::Set {
                key: key.clone(),
                value: value.clone(),
            }))
        }
        "list" => {
            let mut json = false;
            for arg in &rest[1..] {
                match arg.as_str() {
                    "--json" => json = true,
                    other => return Err(format!("unknown option {other:?}")),
                }
            }
            Ok(Some(Command::List { json }))
        }
        "dump" => {
            extra(1)?;
            Ok(Some(Command::Dump))
        }
        other => Err(format!(
            "unknown config command {other:?}; try `hyprstroke config --help`"
        )),
    }
}

/// Runs one `config` command against `path`, writing its output to `out`.
pub fn execute(command: &Command, path: &Path, out: &mut dyn Write) -> Result<(), Error> {
    match command {
        Command::Get { key } => {
            let config = load(path)?;
            match config.get_key(key)? {
                Some(value) => writeln!(out, "{value}")?,
                None => writeln!(out, "unset")?,
            }
        }
        Command::Set { key, value } => {
            let mut config = load(path)?;
            config.set_key(key, value)?;
            Config::save(path, &config)?;
        }
        Command::List { json } => {
            let config = load(path)?;
            if *json {
                write_json(&config, out)?;
            } else {
                for spec in KEYS {
                    match config.get_key(spec.name)? {
                        Some(value) => writeln!(out, "{} = {value}", spec.name)?,
                        None => writeln!(out, "{} = unset", spec.name)?,
                    }
                }
            }
        }
        Command::Dump => {
            let config = load(path)?;
            let text = toml::to_string_pretty(&config)?;
            write!(out, "{text}")?;
        }
    }
    Ok(())
}

fn load(path: &Path) -> Result<Config, ConfigError> {
    if path.exists() {
        Config::load(path)
    } else {
        Ok(Config::default())
    }
}

fn write_json(config: &Config, out: &mut dyn Write) -> Result<(), Error> {
    let table = toml::Value::try_from(config)?;
    write!(out, "{{")?;
    for (index, spec) in KEYS.iter().enumerate() {
        if index > 0 {
            write!(out, ",")?;
        }
        write!(out, "{}:", json_string(spec.name))?;
        match lookup(&table, spec.name) {
            Some(value) => write!(out, "{}", json_value(value))?,
            None => write!(out, "null")?,
        }
    }
    writeln!(out, "}}")?;
    Ok(())
}

fn json_value(value: &toml::Value) -> String {
    match value {
        toml::Value::String(text) => json_string(text),
        toml::Value::Integer(number) => number.to_string(),
        toml::Value::Float(number) => format_float(*number),
        toml::Value::Boolean(flag) => flag.to_string(),
        toml::Value::Datetime(datetime) => json_string(&datetime.to_string()),
        toml::Value::Array(items) => format!(
            "[{}]",
            items.iter().map(json_value).collect::<Vec<_>>().join(",")
        ),
        toml::Value::Table(table) => {
            let fields: Vec<String> = table
                .iter()
                .map(|(key, value)| format!("{}:{}", json_string(key), json_value(value)))
                .collect();
            format!("{{{}}}", fields.join(","))
        }
    }
}

fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error(transparent)]
    Key(#[from] KeyError),
    #[error("cannot serialise config: {0}")]
    Serialize(#[from] toml::ser::Error),
    #[error("{0}")]
    Io(#[from] std::io::Error),
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::AtomicU64;
    use std::sync::atomic::Ordering;

    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    fn temp_path() -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "hyprstroke-config-cli-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("config.toml")
    }

    fn run(command: Command, path: &Path) -> String {
        let mut out = Vec::new();
        execute(&command, path, &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn parse_reads_each_command() {
        assert_eq!(
            parse(&args(&["config", "get", "anchor"])).unwrap(),
            Some(Command::Get {
                key: "anchor".to_owned()
            })
        );
        assert_eq!(
            parse(&args(&["config", "set", "anchor", "top_left"])).unwrap(),
            Some(Command::Set {
                key: "anchor".to_owned(),
                value: "top_left".to_owned()
            })
        );
        assert_eq!(
            parse(&args(&["config", "list", "--json"])).unwrap(),
            Some(Command::List { json: true })
        );
        assert_eq!(
            parse(&args(&["config", "list"])).unwrap(),
            Some(Command::List { json: false })
        );
        assert_eq!(
            parse(&args(&["config", "dump"])).unwrap(),
            Some(Command::Dump)
        );
    }

    #[test]
    fn parse_returns_none_for_help_and_empty() {
        assert_eq!(parse(&args(&["config", "--help"])).unwrap(), None);
        assert_eq!(parse(&args(&["config", "set", "-h"])).unwrap(), None);
        assert_eq!(parse(&args(&["config"])).unwrap(), None);
    }

    #[test]
    fn parse_rejects_unknown_commands_and_missing_values() {
        assert!(parse(&args(&["config", "wat"])).is_err());
        assert!(parse(&args(&["config", "get"])).is_err());
        assert!(parse(&args(&["config", "set", "anchor"])).is_err());
        assert!(parse(&args(&["config", "get", "anchor", "extra"])).is_err());
        assert!(parse(&args(&["config", "list", "--json", "--wat"])).is_err());
        assert!(parse(&args(&["config", "dump", "extra"])).is_err());
        assert!(parse(&args(&["other", "dump"])).is_err());
    }

    #[test]
    fn set_get_list_and_dump_share_one_file() {
        let path = temp_path();

        assert_eq!(
            run(
                Command::Set {
                    key: "max_keys".to_owned(),
                    value: "4".to_owned()
                },
                &path
            ),
            ""
        );
        assert!(path.is_file());
        assert_eq!(
            run(
                Command::Get {
                    key: "max_keys".to_owned()
                },
                &path
            ),
            "4\n"
        );

        let list = run(Command::List { json: false }, &path);
        assert!(list.contains("max_keys = 4"), "{list}");
        assert!(list.contains("width = unset"), "{list}");

        let json = run(Command::List { json: true }, &path);
        assert!(json.starts_with('{') && json.ends_with("}\n"), "{json}");
        assert!(json.contains("\"max_keys\":4"), "{json}");
        assert!(json.contains("\"width\":null"), "{json}");
        assert!(
            json.contains("\"colors.background\":\"#161616ff\""),
            "{json}"
        );

        let dump = run(Command::Dump, &path);
        let parsed: Config = toml::from_str(&dump).unwrap();
        assert_eq!(parsed.max_keys, 4);
    }

    #[test]
    fn get_and_dump_fall_back_to_defaults_without_a_file() {
        let path = temp_path();
        assert_eq!(
            run(
                Command::Get {
                    key: "anchor".to_owned()
                },
                &path
            ),
            "bottom_center\n"
        );
        assert!(!path.exists(), "get must not create the config");
        let dump = run(Command::Dump, &path);
        assert!(dump.contains("anchor = \"bottom_center\""), "{dump}");
    }

    #[test]
    fn set_reports_bad_keys_and_keeps_the_file_unchanged() {
        let path = temp_path();
        run(
            Command::Set {
                key: "max_keys".to_owned(),
                value: "5".to_owned(),
            },
            &path,
        );
        let before = std::fs::read_to_string(&path).unwrap();

        let mut out = Vec::new();
        let err = execute(
            &Command::Set {
                key: "nope".to_owned(),
                value: "1".to_owned(),
            },
            &path,
            &mut out,
        )
        .unwrap_err();
        assert!(err.to_string().contains("unknown config key"), "{err}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before);

        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn json_strings_escape_quotes_and_controls() {
        assert_eq!(json_string("a\"b\\c\nd"), "\"a\\\"b\\\\c\\nd\"");
    }
}
