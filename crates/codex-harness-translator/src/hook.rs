//! Codex's hook payload, read as the hook the Nexus is reported: the event's
//! name chooses the hook, and the thread's id names its session.

use harness::{FilePath, SessionId, Trigger};
use serde_json::Value;
use signal_codex_harness_nexus::{
    Diagnostic, FieldPath, Hook, ParseFailure, PostCompact_Data, SessionStart_Data,
};

use crate::generated::hook::{HookInterpretable, HookPayload};

/// A text field of the payload; a field missing or not text is invalid.
fn text<'payload>(value: &'payload Value, field: &str) -> Result<&'payload str, ParseFailure> {
    value
        .get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| ParseFailure::InvalidField(FieldPath(format!("/{field}"))))
}

impl HookInterpretable for HookPayload {
    fn hook(&self) -> Result<Hook, ParseFailure> {
        let value: Value = serde_json::from_str(&self.0)
            .map_err(|error| ParseFailure::InvalidJson(Diagnostic(error.to_string())))?;
        let session_id = || text(&value, "session_id").map(|id| SessionId(id.into()));
        match text(&value, "hook_event_name")? {
            "SessionStart" => Ok(Hook::SessionStart(SessionStart_Data {
                session_id: session_id()?,
                // A session started with no rollout yet names none, or a
                // blank one.
                file_path_option: value
                    .get("transcript_path")
                    .and_then(Value::as_str)
                    .filter(|path| !path.trim().is_empty())
                    .map(|path| FilePath(path.into())),
            })),
            "PermissionRequest" => Ok(Hook::PermissionRequest(session_id()?)),
            "PostToolUse" => Ok(Hook::PostToolUse(session_id()?)),
            "PostCompact" => Ok(Hook::PostCompact(PostCompact_Data {
                session_id: session_id()?,
                trigger: match text(&value, "trigger")? {
                    "manual" => Trigger::Manual,
                    "auto" => Trigger::Automatic,
                    _ => return Err(ParseFailure::InvalidField(FieldPath("/trigger".into()))),
                },
            })),
            _ => Err(ParseFailure::InvalidField(FieldPath(
                "/hook_event_name".into(),
            ))),
        }
    }
}
