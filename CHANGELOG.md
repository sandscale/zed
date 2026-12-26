# Changelog

## Unreleased

## 0.1.0

First release of Sandscale for Zed.

- Registers one context server, `sandscale`, which Zed starts as `sandscale mcp` of the Sandscale
  CLI. The CLI keeps the sign-in; the extension holds no credential and makes no network call.
- One setting, `cli_path` (bare `sandscale` or an absolute path to the Sandscale CLI). Any other
  program, argument, environment variable or key is refused, because a project's
  `.zed/settings.json` can override extension settings.
- Install guide and settings schema inside Zed's Configure Server dialog.
- Zed also connects to the hosted server `https://mcp.sandscale.dev/mcp` natively with its own
  sign-in; no extension is needed for that.
- Not offered, because Zed's extension API has no such feature: status bar, panels, slash
  commands. The agent and the console cover them.
