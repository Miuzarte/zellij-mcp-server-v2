# 读写终端

读写工具用于向当前 tab 和 pane 写入内容、发送按键，以及导出屏幕。

## 写入文本

`write` 会写入文本，并可选择是否追加换行。默认会追加换行，因此适合执行命令：

```json
{"text":"ls","add_newline":true}
```

`write_multiple` 会按顺序写入多条命令，每条命令都会追加换行。

## 发送按键

`send_key` 支持常见特殊按键，例如：

- `ctrl+c`
- `ctrl+d`
- `enter`
- `tab`
- `escape`
- `up`
- `down`
- `f1`

## 导出屏幕

`dump_screen` 默认导出当前 viewport。可以传入：

- `lines`：导出最后 N 行。
- `start` 和 `end`：导出从 1 开始计数的行范围。
- `include_scrollback`：导出完整 viewport 时是否包含 scrollback。

`set_log_dir` 可以设置持久化 screen dump 目录。设置后，dump 文件会写入该目录。
