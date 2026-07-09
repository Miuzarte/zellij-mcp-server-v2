# Tab 管理

Tab 工具操作目标 session 中的 Zellij tab。

## 常用操作

- `list_tabs`：列出所有 tab，并标记当前 tab。
- `new_tab`：创建新 tab，可指定名称。
- `switch_tab`：按名称切换 tab。
- `rename_tab`：重命名当前 tab；省略新名称时恢复默认名称。
- `close_tab`：关闭当前 tab。
- `show_layout`：导出当前 session layout。

## 无 UI client 的情况

当没有真实 Zellij UI client 连接时，底层 manager 会短暂以 UI client 身份附加，以便 `DumpLayout`、`DumpScreen` 和 tab 定位类操作能获得正确上下文。

## CLI 对应命令

```text
list-tab
new-tab [name]
attach-tab <tab-name>
rename-tab <name>
close-tab
show-layout
```
