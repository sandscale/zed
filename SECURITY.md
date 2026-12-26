<!-- Copyright 2026 Sandscale, Inc. -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Security policy

## Reporting a vulnerability

Do not open a public issue for a suspected vulnerability. Report it privately:

- through GitHub's private vulnerability reporting on this repository (Security tab, "Report a
  vulnerability"), or
- by email to security@neuralinverse.com with the subject `[VULN]` and a short description.

Include the extension version, the Zed version, what you observed, how to reproduce it and its
impact. We acknowledge a complete report within two business days and coordinate disclosure after a
fix. Please give us a reasonable time to fix an issue before you disclose it.

## Scope

This repository is the Sandscale extension for Zed. It holds no credential, makes no network call
and starts only the Sandscale CLI (`sandscale mcp`); `cli_path` is held to the CLI because a
project's `.zed/settings.json` is not trusted. A way to make the extension start another program
or pass arguments or environment is in scope. Issues in the Sandscale service itself (API, console,
sandboxes) go to the same address. Never include real tokens in a report.

## Supported versions

The latest release receives security fixes.
