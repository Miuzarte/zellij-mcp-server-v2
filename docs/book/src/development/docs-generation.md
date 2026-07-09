# 文档生成

文档站点使用 mdBook。源码位于：

```text
docs/book/
```

自动生成的参考文档来自 Rust 代码中的 clap 定义和 MCP tool JSON schema。

## 生成参考文档

运行：

```bash
cargo run --bin gen_docs
```

该命令会生成：

```text
docs/book/src/reference/cli-command.md
docs/book/src/reference/mcp-command.md
```

这两个文件由代码生成，请不要手动编辑。

## 构建 mdBook

运行：

```bash
mdbook build docs/book
```

输出目录为：

```text
docs/book/book
```

## 本地预览

运行：

```bash
mdbook serve docs/book
```

然后在浏览器中打开 mdBook 输出的本地地址。
