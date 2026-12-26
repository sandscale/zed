# Sandscale in the official MCP registry

Sandscale's hosted MCP server is published in the official MCP registry
(https://registry.modelcontextprotocol.io) as `dev.sandscale/sandscale`: one remote,
`streamable-http` at https://mcp.sandscale.dev/mcp, with no header (clients sign in with OAuth).

`server.json` is a copy of that entry, kept so a change to the hosted server's address or
description is reviewed in one place. It is republished with `mcp-publisher publish` (the
`dev.sandscale` namespace is proved by a DNS record of sandscale.dev). Nothing in this repository
publishes it.
