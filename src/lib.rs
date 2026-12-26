// Copyright 2026 Sandscale, Inc.
// SPDX-License-Identifier: Apache-2.0

//! Sandscale for Zed. The extension registers one context server, `sandscale`, which Zed starts
//! as the Sandscale CLI's MCP server (`sandscale mcp`) for its Agent Panel. See config.rs for the
//! settings and why the program is held to the Sandscale CLI.

pub mod config;

use zed_extension_api::{
    self as zed, settings::ContextServerSettings, Command, ContextServerConfiguration,
    ContextServerId, Project, Result,
};

struct SandscaleExtension;

impl zed::Extension for SandscaleExtension {
    fn new() -> Self {
        SandscaleExtension
    }

    fn context_server_command(
        &mut self,
        id: &ContextServerId,
        project: &Project,
    ) -> Result<Command> {
        if id.as_ref() != config::CONTEXT_SERVER_ID {
            return Err(format!("Sandscale: unknown context server {}", id.as_ref()));
        }
        let stored = ContextServerSettings::for_project(config::CONTEXT_SERVER_ID, project)?;
        let settings = config::parse_settings(stored.settings.as_ref())?;
        let cmd = config::server_command(&settings);
        Ok(Command {
            command: cmd.command,
            args: cmd.args,
            env: cmd.env,
        })
    }

    fn context_server_configuration(
        &mut self,
        id: &ContextServerId,
        _project: &Project,
    ) -> Result<Option<ContextServerConfiguration>> {
        if id.as_ref() != config::CONTEXT_SERVER_ID {
            return Ok(None);
        }
        Ok(Some(ContextServerConfiguration {
            installation_instructions: config::INSTALLATION_INSTRUCTIONS.to_string(),
            default_settings: config::DEFAULT_SETTINGS.to_string(),
            settings_schema: config::SETTINGS_SCHEMA.to_string(),
        }))
    }
}

zed::register_extension!(SandscaleExtension);
