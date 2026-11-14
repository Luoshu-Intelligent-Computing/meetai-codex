# meetai-codex — Fork Notes

This repository is a fork of [openai/codex](https://github.com/openai/codex) maintained for the
MeetAI product. It diverges from upstream in one focused area: MCP `_meta` pass-through for
MeetAI-specific context fields.

## What this fork does

When the Codex agent calls a tool on the `meetai_resource` MCP server, it reads two context values
from the session's application context and forwards them as `_meta` fields in the MCP request:

| `_meta` key               | Source (`application` context key) | Purpose                                    |
|---------------------------|------------------------------------|--------------------------------------------|
| `meetai/library_scope`    | `application` object (minus `selected_sources`) | Library / knowledge-base scope for the tool |
| `meetai/selected_sources` | `application.selected_sources`     | Pre-selected documents and tasks            |

The fork performs **no validation** of these values. Structural validation (schema, field names,
UUID format, list length limits) is the responsibility of the agent server
(`meetai-agent/server/src/handlers/agent_resources/scope.rs`). The fork is purely a transparent
carrier: it reads what the client sent and places it in `_meta` unchanged.

## Why validation lives in the agent, not the fork

- The agent already validates every field before using it (`selected_sources_from_mcp_meta`,
  `library_scope_from_mcp_meta`). Duplicating that logic in the fork creates two code paths that
  can drift out of sync whenever the schema evolves.
- The fork cannot know which tools are semantically meaningful recipients of
  `meetai/selected_sources`; the agent enforces that at the handler level.
- Keeping the fork minimal makes upstream merges easier: the diff to upstream is small and
  contained in `codex-rs/core/src/mcp_tool_call.rs`.

## Upstream merge policy

Rebase onto upstream tags rather than merge. Resolve conflicts in `mcp_tool_call.rs` by keeping
the MeetAI pass-through additions and discarding any upstream changes to the removed validation
helpers (they no longer exist in this fork).

The only files that diverge from upstream in a load-bearing way:

- `codex-rs/core/src/mcp_tool_call.rs` — `snapshot_meetai_library_scope`,
  `snapshot_meetai_selected_sources`, `augment_meetai_library_scope_request_meta`,
  `augment_meetai_selected_sources_request_meta`
- `codex-rs/core/src/mcp_tool_call_tests.rs` — pass-through tests for the above
