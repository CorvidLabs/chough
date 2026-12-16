---
change: session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer
artifact: design
---

# Design

In `src/sessions.rs`:
1. Factor `create_with_previous(root, key, objective, intent_scope, modules) -> Result<(String, Option<String>)>` called by both `create(...)` (for `chough init`) and `SessionCommand::New`.
2. Inside `create_with_previous`, under `lock_project(root)?` and before `point(root, &id)?`, read `let previous = active(root).ok();` (ignoring errors when no open session was active).
3. In `SessionCommand::New`, when `previous` is `Some(old)`:
   - Print on stderr: `chough: active session was {old}. It is now {id}. Other shells in this checkout still follow the pointer unless they pass --session or set CHOUGH_SESSION.`
   - Include `"previous": old` in the JSON response.
4. When `previous` is `None`, emit no stderr warning and omit `"previous"` from JSON.
