# Sandscale for Zed

A Zed extension that gives Zed's Agent Panel the Sandscale tools through the MCP server of the
Sandscale CLI (`sandscale mcp`): the agent can start a sandbox, run commands and tests in it, read
the output, move files and stop it. Licensed under Apache-2.0.

Zed can also connect to the hosted Sandscale MCP server directly, with its own browser sign-in and
no extension:

```json
"context_servers": {
  "sandscale": { "url": "https://mcp.sandscale.dev/mcp" }
}
```

## What a Zed extension can do (zed_extension_api 0.7.0, Zed 0.205 and later)

| Feature | Possible in a Zed extension? | What this repository does |
| --- | --- | --- |
| Hosted Sandscale MCP server with OAuth | Not through an extension: remote servers are added in Zed's settings and Zed runs the sign-in | The settings entry above |
| MCP server as an extension | Yes (a context server command) | Context server `sandscale` starting `sandscale mcp` |
| Slash commands (status, list, run) | No: extension slash commands were removed from Zed | The MCP tools and prompts in the Agent Panel |
| Open a workspace over SSH | No extension API; Zed's own remote development does it | `sandscale workspace ssh-config`, then `zed ssh://ss-NAME/path` |

Zed's extension registry does not accept new MCP server extensions at the moment (its publishing
prerequisites, "MCP Server Extensions"; tracked in zed-industries/zed issue 59351). Until that
changes, install this extension as a dev extension: Extensions, Install Dev Extension, choose a
clone of this repository (or the `dist/` folder of a release).

## Security

- The extension makes no network call, asks Zed for no capability and never sees a token. The CLI
  keeps its own session (`sandscale login`); Sandscale's server decides every action.
- A project's `.zed/settings.json` can override the settings, and a cloned repository is not
  trusted, so `cli_path` is held to the Sandscale CLI (the bare name `sandscale` or an absolute path
  ending in `sandscale` or `sandscale.exe`), and no arguments or environment can be added
  (`src/config.rs`, tests `refuses_other_programs`, `refuses_unknown_keys_and_wrong_types`).

## Build and test

Rust stable with the `wasm32-wasip2` target (Zed builds extensions as WebAssembly components).

```sh
cargo test                                   # unit and manifest tests
SANDSCALE_E2E_CLI=/abs/path/to/sandscale cargo test --test e2e_cli -- --nocapture   # needs a signed-in CLI
./package.sh                                 # tests, wasm32-wasip2 build, dist/sandscale-zed-<version>.tar.gz
```

See `CONTRIBUTING.md` and `SECURITY.md`.
