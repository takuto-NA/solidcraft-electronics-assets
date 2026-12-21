use crate::{Catalog, Error, Params, Result, Runner, execute, manifest::dialog_patch};
use serde_json::Value;

wit_bindgen::generate!({path:"wit",world:"command-dialog-plugin"});

use craft::plugin::types::{CommandFailure, FieldFailure, PluginError};
use craft::plugin::{commands, storage};
use exports::craft::plugin::{dialog_provider, entry};

struct Host {
    error: Option<PluginError>,
}

impl Runner for Host {
    fn run(&mut self, command: &str, args: Value) -> Result<Value> {
        match commands::run(command, &args.to_string()) {
            Ok(reply) => Ok(serde_json::from_str(&reply)?),
            Err(error) => {
                let reason = format!("{error:?}");
                self.error = Some(error);
                Err(Error::Host(reason))
            }
        }
    }

    fn save_snapshot(&mut self, path: &str, bytes: &[u8]) -> Result<()> {
        match storage::put_blob(path, bytes, false, false) {
            Ok(_) => Ok(()),
            Err(error) => {
                let reason = format!("{error:?}");
                self.error = Some(error);
                Err(Error::Host(reason))
            }
        }
    }
}

fn typed(error: Error) -> PluginError {
    match error {
        Error::Invalid { field, reason } => {
            PluginError::InvalidInput(FieldFailure { field, reason })
        }
        Error::Unsupported(reason) => PluginError::Unsupported(reason),
        Error::Host(reason) => PluginError::CommandFailed(CommandFailure {
            command: "electronics-assets".into(),
            reason,
        }),
    }
}

fn parse<T: serde::de::DeserializeOwned>(params: &str) -> std::result::Result<T, PluginError> {
    if params.len() > 16 * 1024 {
        return Err(typed(crate::invalid(
            "params",
            "inputs are limited to 16 KiB",
        )));
    }
    serde_json::from_str(params).map_err(|e| typed(crate::invalid("params", e.to_string())))
}

struct Electronics;

impl entry::Guest for Electronics {
    fn execute(name: String, json: String) -> std::result::Result<String, PluginError> {
        let params: Params = parse(&json)?;
        let catalog = Catalog::embedded().map_err(typed)?;
        let mut host = Host { error: None };
        let result = execute(&mut host, &catalog, &name, &params).map(|value| value.to_string());
        match result {
            Ok(reply) => Ok(reply),
            Err(error) => Err(host.error.take().unwrap_or_else(|| typed(error))),
        }
    }
}

impl dialog_provider::Guest for Electronics {
    fn update_fields(name: String, values: String) -> std::result::Result<String, PluginError> {
        let values: Value = parse(&values)?;
        dialog_patch(&name, &values)
            .map(|value| value.to_string())
            .map_err(typed)
    }
}

export!(Electronics);
