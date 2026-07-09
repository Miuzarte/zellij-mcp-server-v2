# MCP stdio

`mcp stdio` 是当前 MCP 服务入口：

```bash
zellij-mcp-server mcp stdio
```

在该模式下，进程通过 stdin 接收 MCP JSON-RPC 消息，通过 stdout 返回 MCP JSON-RPC 响应。stdout 不应出现横幅、诊断日志或面向人的提示。

## 推荐调用顺序

1. MCP client 启动子进程。
2. 发送 `initialize`。
3. 发送 `notifications/initialized`。
4. 调用 `attach_session` 或 `new_session`。
5. 调用 tab、pane、readwrite 相关工具。

## Session 选择

多数工具都接受可选的 `session_name` 参数。未提供时使用当前 session。当前 session 会在 `attach_session` 或 `new_session` 成功后自动设置。

## 错误处理

工具级错误会以 MCP `CallToolResult` 的 `isError` 返回，并在内容中给出错误文本。协议级错误仍按 JSON-RPC error 返回。
