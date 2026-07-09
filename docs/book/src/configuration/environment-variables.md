# 环境变量

## ZELLIJ_BIN_PATH

覆盖 Zellij 可执行文件路径。

```bash
ZELLIJ_BIN_PATH=/usr/local/bin/zellij zellij-mcp-server mcp stdio
```

未设置时默认使用 `zellij`，由系统 `PATH` 解析。

## ZELLIJ_SOCKET_DIR

覆盖 Zellij socket 搜索目录。

```bash
ZELLIJ_SOCKET_DIR=/run/user/1000/zellij/contract_version_1 zellij-mcp-server cli
```

未设置时使用 `zellij-utils` 提供的默认 socket 目录。

## RUST_LOG

控制 tracing 日志级别。

```bash
RUST_LOG=debug zellij-mcp-server mcp stdio
```

在 `mcp stdio` 模式下，日志写到 stderr，避免污染 stdout 上的 MCP 协议帧。

## ZELLIJ_MCP_HISTORY

控制交互式 CLI 是否启用历史记录。可设置为 `true` 或 `false`。

```bash
ZELLIJ_MCP_HISTORY=false zellij-mcp-server cli
```
