# 路径解析

## Zellij 可执行文件

默认情况下，程序使用 `zellij` 作为可执行文件名称，并交给系统 `PATH` 解析。

如果需要指定自定义位置，使用 `ZELLIJ_BIN_PATH`：

```bash
ZELLIJ_BIN_PATH=/opt/zellij/bin/zellij zellij-mcp-server mcp stdio
```

## Socket 目录

程序会从 `ZELLIJ_SOCKET_DIR` 或默认 Zellij socket 目录中查找 session socket。

创建新 session 时，配置会尽量使用 Zellij 的 contract version 目录，避免把 socket 放到错误层级。

## Session socket

附加到 session 时，程序会按 session 名称查找可用 socket，并通过 Zellij IPC probe 确认 session 仍然可用。
