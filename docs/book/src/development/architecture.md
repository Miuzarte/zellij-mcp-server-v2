# 架构

项目主要由四层组成。

## CLI 层

`src/cli.rs` 定义顶层命令。当前入口包括：

- `cli`：启动交互式 REPL。
- `mcp stdio`：启动 MCP stdio 服务。

## MCP 层

`src/mcp/` 负责 MCP ServerHandler、工具注册和 MCP 侧 session 状态管理。

工具分组位于 `src/mcp/tools/`：

- `session.rs`
- `tab.rs`
- `pane.rs`
- `readwrite.rs`

MCP 层只做参数解析、输出格式化和错误包装，实际 Zellij 操作委托给 manager 层。

## Manager 层

`src/manager/` 封装单个 Zellij session 的操作，包括 tab、pane、读写和 layout 查询。

MCP 使用 `McpSessionManager` 管理多个已附加 session，并记录当前 session。

## IPC 层

`src/zellij_ipc/` 封装 Zellij IPC 消息、action 构造和 socket 连接。manager 层通过它与 Zellij server 通信。
