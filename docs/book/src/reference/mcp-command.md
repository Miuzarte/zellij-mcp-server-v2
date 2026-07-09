 - 由 [gen_docs.rs](../../../../src/bin/gen_docs.rs) 生成，请勿手动编辑。
 - 生成日期：2026-07-09

# MCP 工具

## attach_pane

附加到指定 pane，后续 pane 相关操作会优先使用它。

**参数：**

- **`pane_id`** `string` *(必填)*

  要附加的 pane ID，例如纯数字、terminal_N 或 plugin_N。

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


## attach_session

按名称附加到已有的 Zellij session。

**参数：**

- **`session_name`** `string` *(必填)*

  要附加的 Zellij session 名称。


## close_pane

关闭当前或已附加的 pane。

**参数：**

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


## close_tab

关闭当前 tab。

**参数：**

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


## detach_pane

从当前 pane 分离，但不关闭该 pane。

**参数：**

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


## detach_session

从已附加的 Zellij session 分离。

**参数：**

- **`session_name`** `string?` *(可选)*

  要分离的 session 名称。未提供时使用当前 session。


## dump_screen

导出当前屏幕内容，可选择最后若干行或从 1 开始计数的行范围。

**参数：**

- **`end`** `integer?` *(可选)*

  结束行号，从 1 开始。必须与 start 同时使用，且不能与 lines 同时使用。

- **`include_scrollback`** `boolean` *(可选)*

  导出完整 viewport 时是否包含 scrollback。默认值为 false。

- **`lines`** `integer?` *(可选)*

  返回最后 N 行。不能与 start 和 end 同时使用。

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。

- **`start`** `integer?` *(可选)*

  起始行号，从 1 开始。必须与 end 同时使用，且不能与 lines 同时使用。


## get_current_pane

获取当前已附加的 pane ID。

**参数：**

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


## get_current_session

获取当前活跃 session 的名称。

## list_panes

列出当前 tab 中的 pane。

**参数：**

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


## list_session_panes

列出整个 session 中的 pane。

**参数：**

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


## list_sessions

列出所有可用的 Zellij session，并标记已附加和当前 session。

## list_tab_panes

列出当前 tab 中的 pane。

**参数：**

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


## list_tabs

列出目标 session 中的所有 tab。

**参数：**

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


## new_session

按名称创建 detached Zellij session，然后自动附加到该 session。

**参数：**

- **`session_name`** `string` *(必填)*

  要创建的 Zellij session 名称。


## new_tab

创建新的 tab。

**参数：**

- **`name`** `string?` *(可选)*

  新 tab 的可选名称。

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


## rename_pane

重命名当前或已附加的 pane。

**参数：**

- **`new_name`** `string` *(必填)*

  当前或已附加 pane 的新名称。

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


## rename_session

重命名 Zellij session。

**参数：**

- **`new_name`** `string` *(必填)*

  Session 的新名称。

- **`session_name`** `string?` *(可选)*

  要重命名的 session 名称。未提供时使用当前 session。


## rename_tab

重命名当前 tab；未提供新名称时恢复默认 tab 名称。

**参数：**

- **`new_name`** `string?` *(可选)*

  当前 tab 的新名称。省略时恢复默认 tab 名称。

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


## select_session

选择当前活跃的已附加 session。

**参数：**

- **`session_name`** `string` *(必填)*

  要设为当前 session 的已附加 session 名称。


## send_key

发送特殊按键，例如 enter、ctrl+c 或 f1。

**参数：**

- **`key`** `string` *(必填)*

  要发送的按键。支持 ctrl+c、ctrl+d、ctrl+z、ctrl+l、插入符控制键、alt
  加单个字符、enter、tab、backspace、escape、delete、insert、home、end、pageup、pagedown、
  方向键、f1 到 f12，以及单个字符。

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


## set_log_dir

设置持久化 screen dump 文件的输出目录。

**参数：**

- **`path`** `string` *(必填)*

  dump_screen 写入持久化 screen dump 的目录。

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


## show_layout

显示当前 session 的 layout。

**参数：**

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


## switch_tab

按名称切换到指定 tab。

**参数：**

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。

- **`tab_name`** `string` *(必填)*

  要切换到的 tab 名称。


## write

向当前 tab 写入文本，可选择是否追加换行，并返回最近的屏幕输出。

**参数：**

- **`add_newline`** `boolean` *(可选)*

  是否在文本后追加换行。默认值为 true。

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。

- **`text`** `string` *(必填)*

  要写入的文本。支持 \n、\t、\r、\e 和 \xNN 等转义序列。


## write_multiple

向当前 tab 写入多条命令，每条命令都会自动追加换行。

**参数：**

- **`commands`** `string[]` *(必填)*

  要写入的命令列表。每条命令都会自动追加换行。

- **`session_name`** `string?` *(可选)*

  目标 session 名称。未提供时使用当前 session。


