# 快速体验

先确认机器上已有可用的 Zellij session：

```bash
zellij ls
```

启动交互式 CLI：

```bash
cargo run -- cli
```

在提示符中附加到某个 session，并写入命令：

```text
>>> attach-session my-session
>>> write ls
>>> dump-screen
```

启动 MCP stdio 服务：

```bash
cargo run -- mcp stdio
```

启动 MCP HTTP 服务：

```bash
cargo run -- mcp http --bind-address 127.0.0.1:3000
```

MCP client 需要先发送 `initialize`，再调用工具。例如常见流程是：

1. 调用 `attach_session` 附加到目标 session。
2. 调用 `write` 向当前 tab 和 pane 写入命令。
3. 调用 `dump_screen` 获取屏幕内容。

如果要通过脚本 smoke test，可以让 MCP client 调用：

```json
{"name":"attach_session","arguments":{"session_name":"my-session"}}
```

然后调用：

```json
{"name":"write","arguments":{"text":"ls","add_newline":true}}
```
