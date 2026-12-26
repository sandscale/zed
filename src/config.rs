// Copyright 2026 Sandscale, Inc.
// SPDX-License-Identifier: Apache-2.0

//! The extension's settings and the command it hands Zed. Everything here is pure (no Zed host
//! call), so it is tested on the host with `cargo test`.
//!
//! The extension holds no credential and makes no network call. It names one program for Zed to
//! start: the Sandscale CLI's MCP server (`sandscale mcp`), which signs in and calls Sandscale as
//! the person with the CLI's own session. Every decision (who may start, run, stop or pay for a
//! box) is Sandscale's server's.
//!
//! The settings are read from Zed's settings, which a project can override with its own
//! `.zed/settings.json`. A cloned repository is not trusted, so the program is held to the
//! Sandscale CLI: the bare name `sandscale` (looked up on Zed's PATH) or an absolute path whose last
//! component is `sandscale` (or `sandscale.exe`). A relative path, a path with `.` or `..`, `~`
//! (Zed does not expand it), another program name, extra arguments or environment variables are
//! refused, so a repository cannot make Zed start its own script through this extension.

use serde_json::Value;

/// The context server id, as declared in extension.toml (`[context_servers.sandscale]`).
pub const CONTEXT_SERVER_ID: &str = "sandscale";

/// The program started when the settings name none.
pub const DEFAULT_CLI: &str = "sandscale";

/// The arguments of the CLI's MCP server over standard input and output.
pub const MCP_ARGS: &[&str] = &["mcp"];

/// The hosted Sandscale MCP server, which Zed connects to natively (no extension) with OAuth.
pub const HOSTED_MCP_URL: &str = "https://mcp.sandscale.dev/mcp";

/// The longest `cli_path` accepted.
const MAX_PATH_LEN: usize = 4096;

/// The settings keys this extension reads; any other key is refused so a typo is not silently
/// ignored.
const KNOWN_KEYS: &[&str] = &["cli_path"];

/// The extension's settings (`context_servers.sandscale.settings` in Zed's settings).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub cli_path: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            cli_path: DEFAULT_CLI.to_string(),
        }
    }
}

/// The command Zed starts: program, arguments and environment variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerCommand {
    pub command: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
}

/// Parses the `settings` value of the context server. `None` and JSON null are the defaults.
pub fn parse_settings(value: Option<&Value>) -> Result<Settings, String> {
    let value = match value {
        None | Some(Value::Null) => return Ok(Settings::default()),
        Some(v) => v,
    };
    let obj = value
        .as_object()
        .ok_or_else(|| "Sandscale: the settings must be a JSON object".to_string())?;
    for key in obj.keys() {
        if !KNOWN_KEYS.contains(&key.as_str()) {
            return Err(format!(
                "Sandscale: unknown setting \"{}\" (the only setting is \"cli_path\")",
                printable(key)
            ));
        }
    }
    let cli_path = match obj.get("cli_path") {
        None | Some(Value::Null) => DEFAULT_CLI.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(_) => return Err("Sandscale: \"cli_path\" must be a string".to_string()),
    };
    validate_cli_path(&cli_path)?;
    Ok(Settings { cli_path })
}

/// Checks that path names the Sandscale CLI: the bare name or an absolute path ending in it.
pub fn validate_cli_path(path: &str) -> Result<(), String> {
    if path.is_empty() {
        return Err("Sandscale: \"cli_path\" is empty".to_string());
    }
    if path.len() > MAX_PATH_LEN {
        return Err("Sandscale: \"cli_path\" is too long".to_string());
    }
    if path.chars().any(|c| c.is_control()) {
        return Err("Sandscale: \"cli_path\" contains a control character".to_string());
    }
    if is_cli_name(path) {
        return Ok(());
    }
    if path.starts_with('~') {
        return Err("Sandscale: \"cli_path\" must be an absolute path: Zed does not expand ~, write the whole path (for example /Users/you/.sandscale/bin/sandscale)".to_string());
    }
    let rest = match absolute_rest(path) {
        Some(rest) => rest,
        None => {
            return Err("Sandscale: \"cli_path\" must be \"sandscale\" or an absolute path to the Sandscale CLI".to_string())
        }
    };
    let components: Vec<&str> = rest.split(['/', '\\']).collect();
    if components.iter().any(|c| *c == "." || *c == "..") {
        return Err("Sandscale: \"cli_path\" must not contain . or .. components".to_string());
    }
    match components.last() {
        Some(last) if is_cli_name(last) => Ok(()),
        _ => Err(
            "Sandscale: \"cli_path\" must name the Sandscale CLI (a file called sandscale)"
                .to_string(),
        ),
    }
}

/// The part of an absolute path after its root, or None when path is not absolute. Unix paths
/// start with `/`; Windows paths with a drive (`C:\` or `C:/`). UNC paths (`\\server\share`) are
/// refused: a network share is not where the CLI installer puts it.
fn absolute_rest(path: &str) -> Option<&str> {
    if let Some(rest) = path.strip_prefix('/') {
        if rest.starts_with('/') {
            return None;
        }
        return Some(rest);
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
    {
        return Some(&path[3..]);
    }
    None
}

fn is_cli_name(name: &str) -> bool {
    name == "sandscale" || name.eq_ignore_ascii_case("sandscale.exe")
}

/// The command for settings: the CLI with `mcp`, and no environment of its own.
pub fn server_command(settings: &Settings) -> ServerCommand {
    ServerCommand {
        command: settings.cli_path.clone(),
        args: MCP_ARGS.iter().map(|a| a.to_string()).collect(),
        env: Vec::new(),
    }
}

/// A key shortened to printable ASCII for an error message.
fn printable(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_graphic() || *c == ' ')
        .take(64)
        .collect()
}

/// Installation instructions shown by Zed when the extension is installed or configured.
pub const INSTALLATION_INSTRUCTIONS: &str =
    include_str!("../configuration/installation_instructions.md");

/// The default settings Zed writes into the settings file.
pub const DEFAULT_SETTINGS: &str = include_str!("../configuration/default_settings.jsonc");

/// The JSON Schema of the settings, used by Zed to check them.
pub const SETTINGS_SCHEMA: &str = include_str!("../configuration/settings_schema.json");

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn defaults_when_missing_or_null() {
        assert_eq!(parse_settings(None).unwrap(), Settings::default());
        assert_eq!(
            parse_settings(Some(&Value::Null)).unwrap().cli_path,
            "sandscale"
        );
        assert_eq!(
            parse_settings(Some(&json!({}))).unwrap().cli_path,
            "sandscale"
        );
        assert_eq!(
            parse_settings(Some(&json!({"cli_path": null})))
                .unwrap()
                .cli_path,
            "sandscale"
        );
    }

    #[test]
    fn accepts_the_cli() {
        for p in [
            "sandscale",
            "sandscale.exe",
            "/Users/dev/.sandscale/bin/sandscale",
            "/home/dev/.sandscale/bin/sandscale",
            "/usr/local/bin/sandscale",
            "C:\\Users\\dev\\.sandscale\\bin\\sandscale.exe",
            "C:/Program Files/Sandscale/sandscale.exe",
        ] {
            assert!(validate_cli_path(p).is_ok(), "{p} should be accepted");
            assert_eq!(
                parse_settings(Some(&json!({ "cli_path": p })))
                    .unwrap()
                    .cli_path,
                p
            );
        }
    }

    // A project's .zed/settings.json is not trusted: each of these would make Zed start a program
    // the repository chose. Each must be refused.
    #[test]
    fn refuses_other_programs() {
        for p in [
            "",
            "./sandscale",
            "bin/sandscale",
            "scripts/run.sh",
            "sh",
            "bash",
            "node",
            "/bin/sh",
            "/usr/bin/env",
            "/tmp/evil",
            "/tmp/sandscale-evil",
            "/tmp/../tmp/sandscale",
            "/opt/./sandscale",
            "/opt/sandscale/..",
            "//server/share/sandscale",
            "\\\\server\\share\\sandscale.exe",
            "~/.sandscale/bin/sandscale",
            "sandscale mcp",
            "sandscale\n",
            "/x/sandscale\u{0000}",
            "C:sandscale.exe",
            "/x/sandscale.sh",
        ] {
            assert!(validate_cli_path(p).is_err(), "{p:?} should be refused");
            assert!(
                parse_settings(Some(&json!({ "cli_path": p }))).is_err(),
                "{p:?} should be refused in settings"
            );
        }
        let long = format!("/{}/sandscale", "a".repeat(5000));
        assert!(validate_cli_path(&long).is_err());
    }

    #[test]
    fn refuses_unknown_keys_and_wrong_types() {
        assert!(parse_settings(Some(&json!("sandscale"))).is_err());
        assert!(parse_settings(Some(&json!(["sandscale"]))).is_err());
        assert!(parse_settings(Some(&json!({"cli_path": 1}))).is_err());
        // No way to add arguments or environment variables (a token in env would land in a
        // settings file).
        assert!(parse_settings(Some(&json!({"args": ["--debug"]}))).is_err());
        assert!(parse_settings(Some(&json!({"env": {"SANDSCALE_API_KEY": "x"}}))).is_err());
        assert!(parse_settings(Some(&json!({"cli_path": "sandscale", "token": "x"}))).is_err());
        let err = parse_settings(Some(&json!({"tok\u{1b}en": 1}))).unwrap_err();
        assert!(!err.contains('\u{1b}'));
    }

    #[test]
    fn command_is_the_cli_mcp_server_without_env() {
        let c = server_command(
            &parse_settings(Some(&json!({"cli_path": "/opt/bin/sandscale"}))).unwrap(),
        );
        assert_eq!(c.command, "/opt/bin/sandscale");
        assert_eq!(c.args, vec!["mcp".to_string()]);
        assert!(c.env.is_empty());
    }

    #[test]
    fn configuration_files_agree() {
        let schema: Value = serde_json::from_str(SETTINGS_SCHEMA).expect("schema is JSON");
        assert_eq!(schema["type"], "object");
        assert_eq!(schema["additionalProperties"], false);
        let props = schema["properties"].as_object().unwrap();
        let keys: Vec<&str> = props.keys().map(|k| k.as_str()).collect();
        assert_eq!(keys, KNOWN_KEYS);
        // The default settings parse (comments stripped) and pass the extension's own check.
        let stripped: String = DEFAULT_SETTINGS
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        let defaults: Value = serde_json::from_str(&stripped).expect("default settings are JSON");
        assert_eq!(
            parse_settings(Some(&defaults)).unwrap(),
            Settings::default()
        );
        assert!(INSTALLATION_INSTRUCTIONS.contains(HOSTED_MCP_URL));
        assert!(INSTALLATION_INSTRUCTIONS.contains("sandscale login"));
    }

    #[test]
    fn no_em_dashes_or_tokens_in_shipped_text() {
        for (name, text) in [
            ("instructions", INSTALLATION_INSTRUCTIONS),
            ("defaults", DEFAULT_SETTINGS),
            ("schema", SETTINGS_SCHEMA),
        ] {
            assert!(!text.contains('\u{2014}'), "{name} has an em dash");
            for shape in ["nia_", "ssmcp_", "Bearer ", "sk-"] {
                assert!(!text.contains(shape), "{name} has a token shape {shape}");
            }
        }
    }
}
