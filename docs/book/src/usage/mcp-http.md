# MCP HTTP

`mcp http` 启动 streamable HTTP MCP 服务：

```bash
zms mcp http --bind-address 127.0.0.1:3000
```

`--bind-address` 默认值是 `127.0.0.1:3000`。启动后 MCP endpoint 为 `/mcp`，健康检查 endpoint 为 `/health`。

启动时会把可访问的 endpoint 写到 stderr。stdout 不输出横幅或状态行，避免影响脚本消费命令数据。

## 健康检查

```bash
curl http://127.0.0.1:3000/health
```

响应包含 `status`、`service` 和 `version` 字段。

## MCP 调用顺序

1. MCP client 连接 `http://127.0.0.1:3000/mcp`。
2. 发送 `initialize`。
3. 发送 `notifications/initialized`。
4. 调用 `attach_session` 或 `new_session`。
5. 调用 tab、pane、readwrite 相关工具。
