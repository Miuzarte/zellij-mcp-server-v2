# AGENTS.md

本文件为 AI 代理在本仓库中处理代码时提供指导。

## Rust 编码规范

- 优先保证代码正确性和清晰性。除非另有说明，速度和效率是次要优先级。
- 不要写用于组织结构或概括代码内容的注释。只有在某段代码的写法存在棘手或不明显的原因时，才用注释解释“为什么”要这样写。
- 不要手动换行注释。每段注释和文档注释都写成一行，让 `cargo +nightly fmt` 负责换行（`.rustfmt.toml` 已设置 `wrap_comments = true`）。如果 fmt 换行后的效果不理想，就重写措辞，而不是手动插入换行。
- 除非是新的逻辑组件，否则优先在现有文件中实现功能。避免创建很多小文件。
- 避免使用会 panic 的函数，例如 `unwrap()`，应改用 `?` 等机制传播错误。
- 小心索引等操作，因为索引越界会 panic。
- 不要用 `let _ =` 静默丢弃可能失败的操作。始终以合适方式处理错误：
    - 当调用方应该处理错误时，用 `?` 传播错误
    - 当确实需要忽略错误但希望保留可见性时，用 `.log_err()` 或类似机制
    - 当需要自定义逻辑时，用 `match` 或 `if let Err(...)` 显式处理错误
    - 示例：避免 `let _ = client.request(...).await?;`，改用 `client.request(...).await?;`
- 实现可能失败的异步操作时，确保错误能传播到 UI 层，让用户获得有意义的反馈。
- 不要创建 `mod.rs` 路径。优先使用 `src/some_module.rs`，而不是 `src/some_module/mod.rs`。
- 创建新 crate 时，优先在 `Cargo.toml` 中用 `[lib] path = "...rs"` 指定库入口路径，而不是使用默认的 `lib.rs`，以保持命名一致且具有描述性，例如 `gpui.rs` 或 `main.rs`。
- 除非明确要求，否则避免创意性扩展。
- 变量名使用完整单词，不要使用缩写，例如不要用 `q` 表示 `queue`。
- 在异步上下文中，用变量遮蔽来限定克隆值的作用域，以提高清晰性并尽量缩短借用引用的生命周期。
  示例：
    ```rust
    executor.spawn({
        let task_ran = task_ran.clone();
        async move {
            *task_ran.borrow_mut() = true;
        }
    });
    ```

## 日志和输出

`zellij-mcp-server` 有多种输出契约。`stdout` 用于协议或命令数据，`stderr` 用于面向人的交互式 UI，`tracing` 用于诊断信息。

**只有调用方明确希望在 stdout 上获得的数据，才使用 `println!` / `print!`：**

- `mcp stdio` 中的 MCP 协议帧。
- 脚本可能消费的可解析命令结果，例如屏幕转储、布局转储、会话列表、标签页列表，或其他显式查询输出。
- 由 clap 自己写出的命令帮助。

**面向人的终端 UI 和契约错误使用 `eprintln!` / `eprint!`：**

- 交互式 CLI 的横幅、提示符、提示、退出消息，以及“未知命令”反馈。
- 命令失败后展示给人的错误消息。
- 用户必须复制或访问的可操作服务器信息，例如启动时打印的 HTTP MCP 端点。

**诊断信息和生命周期事件使用 `tracing`：**

- `error!`：即将传播或终止进程的不可恢复失败。
- `warn!`：默认日志级别下应该可见的可恢复回退或清理失败。
- `info!`：服务器生命周期标记，例如绑定地址、接受连接、选择 session 或关闭。
- `debug!`：低层级排障细节，例如解析后的路径、原始协议状态、重试和分支决策。

### `stdout` 与 `stderr`

输出流的选择是公共契约的一部分：

- **`mcp stdio`**：绝不要向 stdout 写入横幅、状态行或诊断信息。在此模式下，stdout 属于 MCP JSON-RPC 传输通道。任何额外的 `println!` 都可能破坏协议。
- **`mcp http`**：stdout 不是协议传输通道，但除非命令文档明确规定输出数据，否则保持安静。生命周期日志优先使用 `tracing::info!`，用户需要看到的启动端点使用 `eprintln!`。
- **`cli` 交互式 shell**：REPL 命令结果可以使用 stdout。REPL UI，包括横幅、提示符、提示、中断消息和退出消息，应使用 stderr，这样 stdout 仍可用于命令数据。

**交互式 REPL 命令的具体规则：**

- `ls`、`lt`、`lp` 的列表行使用 `println!`。
- `ds` 的 screen dump 内容使用 `println!`。
- 横幅、错误、成功提示和保存路径提示使用 `eprintln!`。

**经验测试：** `zellij-mcp-server ... 2>/dev/null | next-tool` 应该只留下下游工具可以合理解析的数据。如果某一行只是为了帮助人理解当前状态，它很可能应该写到 stderr 或 `tracing`。

**不要把用户数据和日志混在一起：**

- 不要从 `mcp stdio` 中 `println!` 启动消息。
- 不要用 `tracing::info!` 输出命令的主要结果，因为用户必须启用日志才能看到自己请求的内容。
- 不要用 `tracing::warn!` 输出普通生命周期进展。预期内的生命周期事件使用 `info!`。

**横幅规则：** 横幅是交互式 UI，不是数据，也不是诊断日志。优先使用 stderr：

```rust
use std::io::{self, Write};

fn show_banner(&self) -> anyhow::Result<()> {
    let mut stderr = io::stderr().lock();

    writeln!(stderr, "{}", "=".repeat(60).dimmed())?;
    writeln!(
        stderr,
        "{}",
        format!("Zellij MCP 交互式 CLI v{}", env!("CARGO_PKG_VERSION"))
            .bold()
            .cyan()
    )?;
    writeln!(stderr, "{}", "=".repeat(60).dimmed())?;
    writeln!(
        stderr,
        "输入 {} 查看可用命令，输入 {} 退出",
        "'help'".cyan(),
        "'exit'".cyan()
    )?;
    writeln!(stderr)?;

    Ok(())
}
```

避免静默丢弃 `writeln!` 的输出错误。当外层函数可以返回 `Result` 时传播错误；当 UI 必须继续运行时显式处理错误。

## 配置入口

保持配置覆盖面有原则，不要添加零散的临时覆盖方式：

- CLI 标志是首选的单次运行覆盖入口。
- 对于用户经常在命令行之外设置的操作性路径，环境变量是可以接受的，例如 `ZELLIJ_BIN_PATH`、`ZELLIJ_SOCKET_DIR`、`RUST_LOG` 和 XDG 目录变量。
- 如果以后添加持久化配置文件，需要明确记录优先级。对于操作性设置，优先采用 `CLI flag > environment variable > config file > built-in default`。
- 不要为本应在 CLI help 中显式展示的行为引入隐藏的环境变量覆盖。
- 不要把密钥或其他机密写入配置文件或日志。如果项目以后需要凭据，应通过明确设计的凭据机制存储，而不是依赖环境中的隐式变量。

## CLI help 文本

Clap 的 `///` 文档注释在通过 `-h` 显示时必须保持在 80 列以内。每个改动过的子命令都要运行实际二进制验证：源码行长度无法反映 clap 的缩进、value name 长度，或 `[possible values: ...]` 这类自动追加提示。将 `Examples:` 和其他长说明放在空白 `///` 行之后，这样它们只会出现在 `--help` 中，而不会出现在 `-h` 中。当这类长说明包含多行或缩进代码块时，例如 `Examples:` 列表，在 struct 或 variant 上添加 `#[command(verbatim_doc_comment)]`，让 clap 保留换行，而不是重新包装成一段。

命令和子命令的 `///` 摘要，也就是 clap 在命令列表中显示的一行描述，不要以句号结尾。多句描述和 `Examples:` 说明使用正常标点。

## 构建和格式化命令

- 编辑代码后，始终运行 `cargo +nightly fmt` 和 `cargo sort -w`。
- 完成所有任务后，始终运行 `cargo build`。
- 完成所有任务后，始终运行 `cargo doc --no-deps --document-private-items`。

CI 的 `lint` job 会在 clippy 和 rustdoc 上都拒绝 warning，因此上面的裸命令本地通过仍可能在 CI 失败。声明完成前要复现精确 gate：

- `cargo clippy --all-targets -- -D warnings`（注意 `--all-targets`：它会覆盖测试和 bench，而普通 `cargo clippy` 会跳过这些目标）。
- `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items`。注意 `rustdoc::invalid_html_tags`：文档注释中的裸 `<word>`，例如 `<name>`，会被解析为未闭合的 HTML 标签并导致构建失败。将这类 token 包在反引号中；但如果该文档注释同时也是 clap 的 `///` help 字符串，反引号会原样渲染到 `-h` 中，此时应改写措辞去掉尖括号。
- `cargo +nightly fmt --check` 是 CI 运行的命令；`cargo +nightly fmt`（不带 `--check`）用于修复格式。

## 变更日志

- 每次有有意义的变更后都更新 `CHANGELOG.md`，例如新功能、bug 修复、破坏性变更、弃用、移除。
- 遵循 [Keep a Changelog 2.0.0](https://keepachangelog.com/en/2.0.0/) 格式。
- 在 `[Unreleased]` 章节下添加条目。
- 每条变更日志保持在大约 100 个字符以内。
- 只使用六种类型：Added、Changed、Deprecated、Removed、Fixed、Security，并按类型分组。
- `Fixed` 表示原行为错误且现在已修正；`Changed` 表示原行为按预期工作，但现在行为发生了变化。
- 破坏性变更用类型内部的行内 `**Breaking:**` 前缀标记，不要放到单独章节。
- 当存在 CVE id 时，`Security` 条目要以该 CVE id 开头。

## 文档

- 添加或修改面向用户的功能、配置项、CLI 行为等内容时，更新 `docs/book/src/` 下的 mdBook 文档。

## 文字风格

- 避免使用长破折号（`—`）。
