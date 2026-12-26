// Copyright 2026 Sandscale, Inc.
// SPDX-License-Identifier: Apache-2.0

//! The manifest Zed reads agrees with the crate and with the Zed registry's rules.

use sandscale_zed::config;

fn read(path: &str) -> toml::Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/").to_string() + path)
        .unwrap();
    assert!(!text.contains('\u{2014}'), "{path} has an em dash");
    toml::from_str(&text).unwrap()
}

#[test]
fn manifest_declares_one_context_server_and_nothing_else() {
    let m = read("extension.toml");
    let cargo = read("Cargo.toml");
    assert_eq!(
        m["version"], cargo["package"]["version"],
        "extension.toml and Cargo.toml versions differ"
    );
    assert_eq!(m["schema_version"].as_integer(), Some(1));
    let id = m["id"].as_str().unwrap();
    // Zed's registry: kebab case, without the words zed or extension.
    assert!(id
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'));
    assert!(!id.contains("zed") && !id.contains("extension"));
    let servers = m["context_servers"].as_table().unwrap();
    assert_eq!(
        servers.keys().collect::<Vec<_>>(),
        vec![config::CONTEXT_SERVER_ID]
    );
    // The extension asks Zed for no capability (no process exec, download or npm install): Zed
    // starts the context server command itself.
    assert!(m.get("capabilities").is_none());
    for removed in [
        "slash_commands",
        "agent_servers",
        "language_servers",
        "grammars",
    ] {
        assert!(m.get(removed).is_none(), "{removed} is declared");
    }
    let desc = m["description"].as_str().unwrap();
    assert!(!desc.is_empty() && desc.len() <= 200);
}

#[test]
fn listing_files_exist() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in [
        "assets/icon.png",
        "assets/icon.svg",
        "registry/mcp-registry/server.json",
        "README.md",
    ] {
        assert!(
            std::path::Path::new(root).join(f).exists(),
            "{f} is missing"
        );
    }
    let png = std::fs::read(std::path::Path::new(root).join("assets/icon.png")).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
}

#[test]
fn mcp_registry_entry_names_the_hosted_server() {
    let root = env!("CARGO_MANIFEST_DIR");
    let text = std::fs::read_to_string(
        std::path::Path::new(root).join("registry/mcp-registry/server.json"),
    )
    .unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    let remotes = v["remotes"].as_array().unwrap();
    assert_eq!(remotes.len(), 1);
    assert_eq!(remotes[0]["url"], config::HOSTED_MCP_URL);
    assert_eq!(remotes[0]["type"], "streamable-http");
    // OAuth: no header carrying a credential is declared.
    assert!(remotes[0].get("headers").is_none());
}
