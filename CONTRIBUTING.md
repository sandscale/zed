<!-- Copyright 2026 Sandscale, Inc. -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Contributing

Thanks for helping. Bug reports and pull requests are welcome; for anything larger than a fix,
open an issue first so we can agree on the approach.

## Ground rules

- The extension decides nothing and holds nothing. It names one program for Zed to start, the
  Sandscale CLI's MCP server. Sandscale's servers decide every action.
- `cli_path` stays held to the Sandscale CLI. Do not add settings for arguments, environment
  variables or other programs: a project's `.zed/settings.json` can override extension settings.
- No network calls, no telemetry, no capabilities in `extension.toml`.
- Every source file starts with the Apache-2.0 header (`Copyright 2026 Sandscale, Inc.` and the
  SPDX line). By contributing you agree your work is licensed under Apache-2.0.

## Build and test

Rust stable with the `wasm32-wasip2` target.

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings
cargo test
./package.sh
```

To try it in Zed: Extensions, Install Dev Extension, choose this folder.

## Pull requests

Keep a change focused, add or update tests, and add a line under "Unreleased" in `CHANGELOG.md`.
CI (`ci.yml`) must pass.
