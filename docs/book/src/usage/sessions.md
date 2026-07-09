# Session 管理

Session 工具用于连接和管理 Zellij session。

## 常用操作

- `list_sessions`：列出当前可用的 Zellij session。
- `attach_session`：附加到已有 session，并设为当前 session。
- `new_session`：创建 detached session，如果已存在则直接附加。
- `select_session`：在已附加 session 之间切换当前 session。
- `detach_session`：从 session 分离。
- `rename_session`：重命名 session。
- `get_current_session`：查看当前 session。

## 当前 session

当前 session 是 MCP 侧维护的状态。tab、pane 和读写工具如果没有显式传入 `session_name`，会使用当前 session。

## CLI 对应命令

```text
list-session
attach-session <name>
new-session <name>
detach-session
rename-session <name>
status
```
