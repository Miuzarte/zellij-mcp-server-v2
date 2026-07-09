# 介绍

`zms` 是一个面向 Zellij 的 MCP 服务和交互式调试工具。它通过 Zellij 的本地 IPC socket 控制已有 session，支持创建 session、切换 tab、选择 pane、写入文本、发送按键、导出屏幕内容和查看 layout。

MCP 入口支持 stdio transport，适合被 MCP client 作为子进程启动：

```text
zms mcp stdio
```

也支持 streamable HTTP transport，适合 MCP client 通过 HTTP 连接：

```text
zms mcp http --bind-address 127.0.0.1:3000
```

项目还提供交互式 CLI，便于在终端中直接验证同一套底层能力：

```text
zms cli
```

## 能力范围

- 管理 Zellij session：创建、附加、分离、选择、重命名和列出。
- 管理 tab：创建、关闭、列出、切换、重命名和导出 layout。
- 管理 pane：列出、附加、分离、关闭、重命名和查看当前 pane。
- 读写终端：写入文本、批量写入命令、发送特殊按键和导出屏幕内容。
- 配置路径：通过环境变量覆盖 Zellij 可执行文件和 socket 目录。

## 输出契约

`mcp stdio` 模式下，stdout 属于 MCP JSON-RPC 协议通道。面向人的错误和日志应写到 stderr 或 tracing，避免污染 MCP 协议帧。`mcp http` 模式下，启动端点写到 stderr，生命周期日志写到 tracing。
