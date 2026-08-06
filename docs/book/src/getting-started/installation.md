# 安装

## 前置条件

需要先安装：

- Rust 工具链，项目使用 Rust 2024 edition。
- Zellij，服务会通过 Zellij 的本地 IPC socket 控制 session。
- `cargo-sort`，用于维护 `Cargo.toml` 依赖排序。
- `mdbook`，仅在构建本文档时需要。

## 从源码构建

在仓库根目录运行：

```bash
cargo build
```

开发时建议同时运行完整检查：

```bash
just check
```

如果没有安装 `just`，可以直接运行 `Justfile` 中列出的命令。

## 运行二进制

开发环境中可以直接通过 `cargo run` 启动：

```bash
cargo run -- mcp stdio
```

HTTP transport 可以指定监听地址：

```bash
cargo run -- mcp http --bind-address 127.0.0.1:3000
```

构建后也可以直接运行目标文件：

```bash
target/debug/zms mcp stdio
```

## 使用 Nix

使用 flake 构建：

```bash
nix build
```

构建结果位于 `result/bin/zms`。flake 会将匹配的 Zellij 添加到 `zms` 的运行时 PATH。

也可以直接运行或安装：

```bash
nix run .# -- mcp stdio
nix profile install .#
```
