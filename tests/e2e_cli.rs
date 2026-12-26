// Copyright 2026 Sandscale, Inc.
// SPDX-License-Identifier: Apache-2.0

//! End to end: start exactly the command the extension hands Zed against a signed-in Sandscale CLI
//! and list its tools over MCP. Skipped unless SANDSCALE_E2E_CLI names the CLI (already signed in
//! to a test account with `sandscale login`). No token is read, printed or stored here.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use sandscale_zed::config;

#[test]
fn cli_mcp_server_lists_sandbox_tools() {
    let cli = match std::env::var("SANDSCALE_E2E_CLI") {
        Ok(p) if !p.is_empty() => p,
        _ => {
            eprintln!("skipped: SANDSCALE_E2E_CLI is not set");
            return;
        }
    };
    let settings = config::parse_settings(Some(&serde_json::json!({ "cli_path": cli })))
        .expect("SANDSCALE_E2E_CLI must name the Sandscale CLI by absolute path");
    let cmd = config::server_command(&settings);
    let mut child = Command::new(&cmd.command)
        .args(&cmd.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start sandscale mcp");
    let mut stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let send = |stdin: &mut std::process::ChildStdin, v: serde_json::Value| {
        writeln!(stdin, "{v}").unwrap();
        stdin.flush().unwrap();
    };
    let wait = |id: u64| -> serde_json::Value {
        loop {
            let line = rx
                .recv_timeout(Duration::from_secs(60))
                .expect("no answer from sandscale mcp");
            let v: serde_json::Value = match serde_json::from_str(&line) {
                Ok(v) => v,
                Err(_) => continue,
            };
            if v["id"] == id {
                return v;
            }
        }
    };
    send(
        &mut stdin,
        serde_json::json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"zed-sandscale-e2e","version":"0.1.0"}}}),
    );
    let init = wait(1);
    assert!(
        init.get("result").is_some(),
        "initialize failed: {}",
        init["error"]
    );
    send(
        &mut stdin,
        serde_json::json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    );
    send(
        &mut stdin,
        serde_json::json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
    );
    let tools = wait(2);
    let names: Vec<String> = tools["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|t| t["name"].as_str().map(String::from))
        .collect();
    assert!(
        names.iter().any(|n| n.starts_with("sandbox")),
        "no sandbox tool in {names:?}"
    );
    let _ = child.kill();
    let _ = child.wait();
}
