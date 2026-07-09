# Pane 管理

Pane 工具用于查看和定位 Zellij pane。

## 常用操作

- `list_panes`：列出当前 tab 中的 pane。
- `list_tab_panes`：列出当前 tab 中的 pane。
- `list_session_panes`：列出整个 session 中的 pane。
- `attach_pane`：附加到指定 pane。
- `detach_pane`：从当前 pane 分离，但不关闭 pane。
- `close_pane`：关闭当前或已附加 pane。
- `rename_pane`：重命名当前或已附加 pane。
- `get_current_pane`：查看 MCP 侧当前附加的 pane。

## Pane ID

Pane ID 可以是纯数字，也可以是 Zellij 输出中的 `terminal_N` 或 `plugin_N` 形式。

## CLI 对应命令

```text
list-pane
list-tab-pane
list-session-pane
attach-pane <pane-id>
detach-pane
rename-pane <name>
close-pane
```
