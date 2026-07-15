# 环境变量

## ZELLIJ_BIN_PATH

覆盖 Zellij 可执行文件路径。

```bash
ZELLIJ_BIN_PATH=/usr/local/bin/zellij zms mcp stdio
```

未设置时默认使用 `zellij`，由系统 `PATH` 解析。

## ZELLIJ_SOCKET_DIR

覆盖 Zellij socket 搜索目录。

```bash
ZELLIJ_SOCKET_DIR=/run/user/1000/zellij/contract_version_1 zms cli
```

未设置时使用 `zellij-utils` 提供的默认 socket 目录。

## RUST_LOG

控制 tracing 日志级别。

```bash
RUST_LOG=debug zms mcp stdio
```

未设置 `RUST_LOG` 时，可使用全局 `-v` 或 `--verbose` 参数提高日志等级。默认等级为 `warn`，
`-v` 为 `info`，`-vv` 为 `debug`，`-vvv` 及以上为 `trace`。

```bash
zms -vv mcp stdio
```

在 `mcp stdio` 模式下，日志写到 stderr，避免污染 stdout 上的 MCP 协议帧。

## ZELLIJ_MCP_HISTORY

控制交互式 CLI 是否启用历史记录。可设置为 `true` 或 `false`。

```bash
ZELLIJ_MCP_HISTORY=false zms cli
```
