# Zellij MCP Server

Use these tools to control Zellij sessions, tabs, panes, and terminal IO through MCP.

## Workflow

1. Use `list_sessions` to inspect available Zellij sessions.
2. Use `attach_session` for an existing session, or `new_session` to create and attach one.
3. Use tab, pane, read, and write tools. They default to the current attached session.
4. Pass `session_name` when you need to target a different attached session.

## Notes

- `attach_session` and `new_session` set the attached session as current.
- `detach_session` clears the current session when detaching it.
- `dump_screen` returns viewport content by default and can select line ranges.
- `write` returns recent screen output after sending text.
