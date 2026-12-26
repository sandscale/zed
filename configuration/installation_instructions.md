# Sandscale

Sandscale runs code, tests and builds for AI agents in isolated cloud sandboxes. This extension
gives Zed's Agent Panel the Sandscale tools through the MCP server of the Sandscale CLI
(`sandscale mcp`). The agent can start a sandbox, run commands and tests in it, read the output,
upload and download files, and stop it. Every limit and permission is decided by Sandscale's
server, as for any other client.

## Set up

1. Install the Sandscale CLI:

   ```sh
   curl -fsSL https://sandscale.dev/install | sh
   ```

2. Sign in once in a terminal. The CLI keeps the session; this extension never sees it.

   ```sh
   sandscale login
   ```

3. Save the settings below. If Zed cannot find `sandscale` on its PATH, set `cli_path` to the
   absolute path the installer printed (for example `/Users/you/.sandscale/bin/sandscale`).

The server shows a green dot under Settings, AI, MCP Servers when it runs. Ask the agent to
"run the tests in a Sandscale sandbox" or use the Sandscale prompts in the Agent Panel.

## Without the CLI

Zed connects to the hosted Sandscale MCP server directly and signs you in with your browser
(OAuth). Add this to your Zed settings instead of installing this extension:

```json
"context_servers": {
  "sandscale": { "url": "https://mcp.sandscale.dev/mcp" }
}
```

Docs: https://docs.sandscale.dev . Privacy: https://sandscale.dev/privacy . Terms:
https://sandscale.dev/terms .
