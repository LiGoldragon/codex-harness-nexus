//! The hooks installed into Codex's homes: our entries merged into each
//! home's `hooks.json`, and their trust recorded through the home's own
//! Codex app server, which names each entry's key and computes its hash.
//!
//! Ours are the command entries whose command is the hook client, the one
//! wanted now or the one last installed. Every other entry, and its trust,
//! stays as it was: an entry's trust is held under its place in the file, so
//! a group of ours that others follow is emptied in place, never removed,
//! and no other entry's place moves.

use std::fs;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use codex_harness_nexus::Reaching as _;
use codex_harness_nexus::emission::{Emittable, Install_Data};
use harness::FilePath;
use meta_signal_codex_harness_nexus::{
    CodexExecutable, Diagnostic, HomeInstallation, Installation, Installations,
};
use serde_json::{Map, Value, json};

use crate::translating::CodexHarnessTranslator;

/// Each home the Install reaches, merged and trusted in turn.
impl Emittable<CodexHarnessTranslator> for Install_Data {
    fn emit(&self, _translator: &CodexHarnessTranslator) -> Installations {
        Installations(
            self.homes()
                .into_iter()
                .map(|home| HomeInstallation {
                    installation: self.installed_into(&home),
                    file_path: home,
                })
                .collect(),
        )
    }
}

/// One home's install: the keys of ours listed before the merge, the
/// merge, then the trust of ours as they now stand.
trait HomeInstalling {
    /// The commands of ours: the wanted client, and the one last installed.
    fn ours(&self) -> Vec<String>;
    fn installed_into(&self, home: &FilePath) -> Installation;
}

impl HomeInstalling for Install_Data {
    fn ours(&self) -> Vec<String> {
        let mut ours = vec![self.hook_client.0.clone()];
        if let Some(installed) = &self.installed_hooks_option
            && installed.hook_client != self.hook_client
        {
            ours.push(installed.hook_client.0.clone());
        }
        ours
    }

    fn installed_into(&self, home: &FilePath) -> Installation {
        let file = HooksFile::of(home);
        let ours = self.ours();
        let before = AppServer::started(&self.codex_executable, home)
            .and_then(|mut server| server.listed(home, &file));
        let wanted: Vec<&str> = if self.codex_homes.0.contains(home) {
            self.hooks.0.iter().map(|hook| hook.0.as_str()).collect()
        } else {
            vec![]
        };
        if let Err(diagnostic) = file.merged(&wanted, &self.hook_client.0, &ours) {
            return Installation::Unmerged(diagnostic);
        }
        let trusted = before.and_then(|before| {
            AppServer::started(&self.codex_executable, home)?.trusted(
                home,
                &file,
                &self.hook_client.0,
                &ours,
                &before,
            )
        });
        match trusted {
            Ok(()) => Installation::Installed,
            Err(diagnostic) => Installation::Untrusted(diagnostic),
        }
    }
}

/// A failure as an installation is told it: its text.
fn diagnostic(failure: impl std::fmt::Display) -> Diagnostic {
    Diagnostic(failure.to_string())
}

/// A home's `hooks.json`, Codex's own name for it.
struct HooksFile {
    path: PathBuf,
}

impl HooksFile {
    fn of(home: &FilePath) -> Self {
        Self {
            path: Path::new(&home.0).join("hooks.json"),
        }
    }

    /// Merges ours into the file: in each event wanted, the first group of
    /// ours keeps its place and runs `client`, or a group of ours is
    /// appended; in every other event, ours are taken out. The file is
    /// written whole and moved into place, only when it changed; one not
    /// there is read as empty.
    fn merged(&self, wanted: &[&str], client: &str, ours: &[String]) -> Result<(), Diagnostic> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => "{}".into(),
            Err(error) => return Err(diagnostic(error)),
        };
        let original: Value = serde_json::from_str(&text).map_err(diagnostic)?;
        let mut document = original.clone();
        let events = document
            .as_object_mut()
            .ok_or_else(|| diagnostic("hooks.json is not an object"))?
            .entry("hooks")
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .ok_or_else(|| diagnostic("hooks.json's hooks is not an object"))?;
        let mut names: Vec<String> = events.keys().cloned().collect();
        for name in wanted {
            if !names.iter().any(|held| held == name) {
                names.push((*name).into());
            }
        }
        for name in names {
            events.merged(&name, wanted.contains(&name.as_str()), client, ours)?;
        }
        if document == original {
            return Ok(());
        }
        let mut written = serde_json::to_string_pretty(&document).map_err(diagnostic)?;
        written.push('\n');
        if let Some(home) = self.path.parent() {
            fs::create_dir_all(home).map_err(diagnostic)?;
        }
        let staged = self.path.with_extension("json.next");
        fs::write(&staged, written).map_err(diagnostic)?;
        fs::rename(&staged, &self.path).map_err(diagnostic)
    }
}

/// The events of a `hooks.json`, each a list of matcher groups holding
/// their handlers; ours merged into one event at a time.
trait EventMerging {
    fn merged(
        &mut self,
        name: &str,
        wanted: bool,
        client: &str,
        ours: &[String],
    ) -> Result<(), Diagnostic>;
}

impl EventMerging for Map<String, Value> {
    fn merged(
        &mut self,
        name: &str,
        wanted: bool,
        client: &str,
        ours: &[String],
    ) -> Result<(), Diagnostic> {
        let is_ours = |handler: &Value| {
            handler
                .get("command")
                .and_then(Value::as_str)
                .is_some_and(|command| ours.iter().any(|held| held == command))
        };
        let groups = self
            .entry(name)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or_else(|| diagnostic(format!("hooks.json's {name} is not a list")))?;
        let holding: Vec<usize> = groups
            .iter()
            .enumerate()
            .filter(|(_, group)| {
                group
                    .get("hooks")
                    .and_then(Value::as_array)
                    .is_some_and(|handlers| handlers.iter().any(is_ours))
            })
            .map(|(index, _)| index)
            .collect();
        let kept = holding.first().copied().filter(|_| wanted);
        if let Some(index) = kept
            && let Some(handlers) = groups[index].get_mut("hooks").and_then(Value::as_array_mut)
        {
            let mut first = true;
            handlers.retain_mut(|handler| {
                if !is_ours(handler) {
                    return true;
                }
                if !first {
                    return false;
                }
                first = false;
                handler["command"] = json!(client);
                true
            });
        }
        let mut taken = false;
        for &index in holding.iter().rev() {
            if Some(index) == kept {
                continue;
            }
            if let Some(handlers) = groups[index].get_mut("hooks").and_then(Value::as_array_mut) {
                handlers.retain(|handler| !is_ours(handler));
                taken = true;
                if handlers.is_empty() && index + 1 == groups.len() {
                    groups.remove(index);
                }
            }
        }
        if wanted && kept.is_none() {
            groups.push(json!({ "hooks": [ { "type": "command", "command": client } ] }));
        }
        if taken && groups.is_empty() {
            self.remove(name);
        }
        Ok(())
    }
}

/// A hook as the app server lists it: where its trust is held, its
/// command, and the hash its definition has now.
struct ListedHook {
    key: String,
    command: String,
    current_hash: String,
}

/// Codex's app server for one home, spoken to over its standard input and
/// output, one JSON message a line; it ends when it is dropped.
struct AppServer {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    last_id: i64,
}

impl AppServer {
    fn started(codex: &CodexExecutable, home: &FilePath) -> Result<Self, Diagnostic> {
        let mut child = Command::new(&codex.0)
            .arg("app-server")
            .env("CODEX_HOME", &home.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(diagnostic)?;
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(diagnostic(
                "the app server's input or output was not opened",
            ));
        };
        let mut server = Self {
            child,
            input,
            output: BufReader::new(output),
            last_id: 0,
        };
        server.requested(
            "initialize",
            json!({ "clientInfo": {
                "name": env!("CARGO_PKG_NAME"),
                "version": env!("CARGO_PKG_VERSION"),
            } }),
        )?;
        server.sent(&json!({ "method": "initialized" }))?;
        Ok(server)
    }

    fn sent(&mut self, message: &Value) -> Result<(), Diagnostic> {
        writeln!(self.input, "{message}").map_err(diagnostic)?;
        self.input.flush().map_err(diagnostic)
    }

    /// The result of one request; the server's notifications and requests
    /// read meanwhile are passed over.
    fn requested(&mut self, method: &str, params: Value) -> Result<Value, Diagnostic> {
        self.last_id += 1;
        let id = self.last_id;
        self.sent(&json!({ "id": id, "method": method, "params": params }))?;
        let mut line = String::new();
        loop {
            line.clear();
            if self.output.read_line(&mut line).map_err(diagnostic)? == 0 {
                return Err(diagnostic(format!(
                    "{method}: the app server ended unanswered"
                )));
            }
            let Ok(message) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if message.get("method").is_some() || message.get("id") != Some(&json!(id)) {
                continue;
            }
            if let Some(error) = message.get("error") {
                return Err(diagnostic(format!("{method}: {error}")));
            }
            return Ok(message.get("result").cloned().unwrap_or(Value::Null));
        }
    }

    /// The hooks listed from the home's `hooks.json`.
    fn listed(&mut self, home: &FilePath, file: &HooksFile) -> Result<Vec<ListedHook>, Diagnostic> {
        let listing = self.requested("hooks/list", json!({ "cwds": [home.0] }))?;
        let source = file.path.to_string_lossy();
        Ok(listing["data"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|entry| entry["hooks"].as_array().into_iter().flatten())
            .filter(|hook| hook["sourcePath"].as_str() == Some(&*source))
            .filter_map(|hook| {
                Some(ListedHook {
                    key: hook["key"].as_str()?.into(),
                    command: hook["command"].as_str()?.into(),
                    current_hash: hook["currentHash"].as_str()?.into(),
                })
            })
            .collect())
    }

    /// Trusts each of ours as it now stands, at its hash now, and forgets
    /// the trust of each place ours held before and holds no more.
    fn trusted(
        &mut self,
        home: &FilePath,
        file: &HooksFile,
        client: &str,
        ours: &[String],
        before: &[ListedHook],
    ) -> Result<(), Diagnostic> {
        let now: Vec<ListedHook> = self
            .listed(home, file)?
            .into_iter()
            .filter(|hook| hook.command == client)
            .collect();
        let mut edits: Vec<Value> = before
            .iter()
            .filter(|held| ours.contains(&held.command))
            .filter(|held| !now.iter().any(|hook| hook.key == held.key))
            .map(|held| {
                json!({
                    "keyPath": format!("hooks.state.{}", quoted(&held.key)),
                    "value": null,
                    "mergeStrategy": "replace",
                })
            })
            .collect();
        if !now.is_empty() {
            let trust: Map<String, Value> = now
                .iter()
                .map(|hook| {
                    (
                        hook.key.clone(),
                        json!({ "trusted_hash": hook.current_hash }),
                    )
                })
                .collect();
            edits.push(json!({
                "keyPath": "hooks.state",
                "value": trust,
                "mergeStrategy": "upsert",
            }));
        }
        if edits.is_empty() {
            return Ok(());
        }
        self.requested(
            "config/batchWrite",
            json!({ "edits": edits, "reloadUserConfig": true }),
        )
        .map(|_| ())
    }
}

impl Drop for AppServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A key as one quoted segment of a key path.
fn quoted(key: &str) -> String {
    format!("\"{}\"", key.replace('\\', "\\\\").replace('"', "\\\""))
}
