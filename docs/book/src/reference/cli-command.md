 - 由 [gen_docs.rs](../../../../src/bin/gen_docs.rs) 生成，请勿手动编辑。
 - 生成日期：2026-07-09

# 交互式 CLI 命令

```text
>>> help
用法: <COMMAND>

命令:
  attach-session     附加到某个 Session 上
  attach-tab         附加到某个 Tab 上
  attach-pane        附加到某个 Pane 上
  close-tab          关闭当前 Tab
  close-pane         关闭当前 Pane
  detach-pane        从当前 Pane 分离
  detach-session     从当前 Session 分离
  dump-screen        显示当前屏幕内容
  dump-lines         显示屏幕的最后几行或连续的几行
  list-session       显示当前活跃的所有 Session
  list-pane          显示当前 Tab 下所有 Pane
  list-session-pane  显示当前 Session 下所有 Pane
  list-tab           显示当前 Session 下所有 Tab
  list-tab-pane      显示当前 Tab 下所有 Pane
  new-tab            创建新的 Tab
  new-session        创建新的 detached Session 并附加
  rename-session     重命名当前 Session
  rename-pane        重命名当前 Pane
  rename-tab         重命名当前 Tab
  send               向当前 Pane 发送按键
  write              向当前 Pane 写入文本
  show-layout        显示当前 layout
  status             显示当前 CLI 状态
  exit               退出交互式 Shell
  help               显示帮助信息
```

## attach-session

```text
>>> attach-session --help
附加到某个 Session 上

用法: attach-session <NAME>

参数:
  <NAME>
          要附加的 Session 名称

选项:
  -h, --help
          显示帮助
```

## attach-tab

```text
>>> attach-tab --help
附加到某个 Tab 上

用法: attach-tab <TAB_NAME>

参数:
  <TAB_NAME>
          要附加的 Tab 名称

选项:
  -h, --help
          显示帮助
```

## attach-pane

```text
>>> attach-pane --help
附加到某个 Pane 上

用法: attach-pane <PANE_ID>

参数:
  <PANE_ID>
          要附加的 Pane ID，例如 terminal_1、plugin_2 或 3

选项:
  -h, --help
          显示帮助
```

## close-tab

```text
>>> close-tab --help
关闭当前 Tab

用法: close-tab

选项:
  -h, --help
          显示帮助
```

## close-pane

```text
>>> close-pane --help
关闭当前 Pane

用法: close-pane

选项:
  -h, --help
          显示帮助
```

## detach-pane

```text
>>> detach-pane --help
从当前 Pane 分离

用法: detach-pane

选项:
  -h, --help
          显示帮助
```

## detach-session

```text
>>> detach-session --help
从当前 Session 分离

用法: detach-session

选项:
  -h, --help
          显示帮助
```

## dump-screen

```text
>>> dump-screen --help
显示当前屏幕内容

用法: dump-screen [OPTIONS]

选项:
  -f, --full
          是否显示包含历史的全部内容，默认为 false

  -h, --help
          显示帮助
```

## dump-lines

```text
>>> dump-lines --help
显示屏幕的最后几行或连续的几行

用法: dump-lines [OPTIONS] <--start <START>|--last <LAST>>

选项:
      --start <START>
          起始行号

      --end <END>
          结束行号

  -l, --last <LAST>
          显示最后几行

  -h, --help
          显示帮助
```

## list-session

```text
>>> list-session --help
显示当前活跃的所有 Session

用法: list-session

选项:
  -h, --help
          显示帮助
```

## list-pane

```text
>>> list-pane --help
显示当前 Tab 下所有 Pane

用法: list-pane

选项:
  -h, --help
          显示帮助
```

## list-session-pane

```text
>>> list-session-pane --help
显示当前 Session 下所有 Pane

用法: list-session-pane

选项:
  -h, --help
          显示帮助
```

## list-tab

```text
>>> list-tab --help
显示当前 Session 下所有 Tab

用法: list-tab

选项:
  -h, --help
          显示帮助
```

## list-tab-pane

```text
>>> list-tab-pane --help
显示当前 Tab 下所有 Pane

用法: list-tab-pane

选项:
  -h, --help
          显示帮助
```

## new-tab

```text
>>> new-tab --help
创建新的 Tab

用法: new-tab [NAME]

参数:
  [NAME]
          创建的 Tab 名称，可选

选项:
  -h, --help
          显示帮助
```

## new-session

```text
>>> new-session --help
创建新的 detached Session 并附加

用法: new-session <NAME>

参数:
  <NAME>
          要创建的 Session 名称

选项:
  -h, --help
          显示帮助
```

## rename-session

```text
>>> rename-session --help
重命名当前 Session

用法: rename-session <NAME>

参数:
  <NAME>
          Session 的新名称

选项:
  -h, --help
          显示帮助
```

## rename-pane

```text
>>> rename-pane --help
重命名当前 Pane

用法: rename-pane <NAME>

参数:
  <NAME>
          Pane 的新名称

选项:
  -h, --help
          显示帮助
```

## rename-tab

```text
>>> rename-tab --help
重命名当前 Tab

用法: rename-tab <NAME>

参数:
  <NAME>
          Tab 的新名称

选项:
  -h, --help
          显示帮助
```

## send

```text
>>> send --help
向当前 Pane 发送按键

用法: send <KEY>

参数:
  <KEY>
          要发送的按键，例如 ctrl+c、enter、tab 或 f1

选项:
  -h, --help
          显示帮助
```

## write

```text
>>> write --help
向当前 Pane 写入文本

用法: write [OPTIONS] <TEXTS>...

参数:
  <TEXTS>...
          要写入的文本，多个文本会依次执行

选项:
  -n, --no-enter
          不在结尾添加回车

  -h, --help
          显示帮助
```

## show-layout

```text
>>> show-layout --help
显示当前 layout

用法: show-layout

选项:
  -h, --help
          显示帮助
```

## status

```text
>>> status --help
显示当前 CLI 状态

用法: status

选项:
  -h, --help
          显示帮助
```

## exit

```text
>>> exit --help
退出交互式 Shell

用法: exit

选项:
  -h, --help
          显示帮助
```

