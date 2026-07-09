# 交互式 CLI

交互式 CLI 用于本地调试和人工操作：

```bash
zellij-mcp-server cli
```

启动后会进入 REPL。输入 `help` 查看命令列表，输入 `exit`、`quit` 或 `q` 退出。

## 常见流程

```text
>>> list-session
>>> attach-session my-session
>>> list-tab
>>> attach-tab editor
>>> write cargo build
>>> dump-screen
```

CLI 命令和 MCP tools 复用同一套 `manager` 能力，因此可以用 CLI 先验证 Zellij IPC 行为，再接入 MCP client。

完整命令参考见 [交互式 CLI 命令](../reference/cli-command.md)。
