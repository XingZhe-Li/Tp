# tp CLI 工具详细设计文档

## 1. 概述

### 1.1 项目目标
开发一个用 Rust 编写的 CLI 工具 `tp` (全称 "teleport")，用于管理目录书签并快速在标记的目录间跳转。

### 1.2 设计原则
- **简单**: 最小化的命令集合，直观的交互
- **快速**: 启动快，响应及时
- **可靠**: 数据持久化，错误处理完善
- **可扩展**: 支持 shell 集成和导入/导出

## 2. 数据结构

### 2.1 Mark 结构体

```rust
pub struct Mark {
    pub name: String,           // 书签名称 (唯一标识)
    pub path: PathBuf,          // 目录绝对路径
    pub created_at: DateTime,   // 创建时间
    pub last_used: Option<DateTime>, // 最后使用时间
    pub use_count: u64,        // 使用次数
}
```

### 2.2 MarkStore 结构体

```rust
pub struct MarkStore {
    pub marks: HashMap<String, Mark>,  // name -> Mark
    pub version: String,                // 配置文件版本
}
```

### 2.3 配置文件格式 (TOML)

```toml
version = "1.0"

[marks.work]
path = "/home/user/projects"
created_at = "2026-01-15T10:30:00Z"
last_used = "2026-05-01T08:00:00Z"
use_count = 42

[marks.home]
path = "/home/user"
created_at = "2026-01-10T00:00:00Z"
last_used = "2026-05-02T22:00:00Z"
use_count = 128

[history]
last_from = "/home/user/documents"  # 上一次跳转的来源目录
```

## 3. CLI 命令设计

### 3.1 add 命令

```bash
tp add <NAME> [PATH]
tp a <NAME> [PATH]
```

**参数:**
- `NAME` (必需): 书签名称，只能包含字母、数字、下划线
- `PATH` (可选): 目录路径，默认使用当前目录

**行为:**
1. 如果 `PATH` 是相对路径，转换为绝对路径
2. 验证路径存在且是目录
3. 如果 `NAME` 已存在，提示是否覆盖
4. 保存到配置文件
5. 输出确认信息

**示例:**
```bash
tp add work ~/projects
tp add home
tp a docs /mnt/docs
```

### 3.2 open 命令

```bash
tp open [NAME]
tp o [NAME]
```

**参数:**
- `NAME` (可选): 书签名称，省略时使用当前目录

**行为:**
1. 如果 `NAME` 指定，查找对应书签
2. 在文件管理器中打开对应目录
3. Windows: 使用 `explorer.exe`
4. Linux: 搜索环境变量 `DESKTOP_OPEN` 或 `XDG_CURRENT_DESKTOP` 对应的文件管理器

**Linux 文件管理器搜索顺序:**
1. `DEEPIN_DESKTOP`, `KDE_FULL_SESSION`, `GNOME_DESKTOP_SESSION` 检测桌面环境
2. 查找已安装的文件管理器: `nautilus`, `dolphin`, `thunar`, `pcmanfm`, `dired`
3. 使用 `xdg-open` 作为兜底方案

**示例:**
```bash
tp open work    # 打开 work 书签的目录
tp open         # 打开当前目录
```

### 3.3 back 命令

```bash
tp back
tp b
```

**行为:**
1. 读取上一次 `tp go` 记录的来源目录
2. 输出该目录路径到 stdout
3. 用于 shell 集成实现 `cd -` 类似功能

**Shell 集成:**
```bash
# 增强版 tp 函数，支持 back
function tp() {
    local target
    case "$1" in
        "")
            target=$(tp go)
            if [ -n "$target" ]; then
                cd "$target"
            fi
            ;;
        "back"|"b")
            target=$(tp back)
            if [ -n "$target" ]; then
                cd "$target"
            fi
            ;;
        *)
            target=$(tp go "$1")
            if [ -n "$target" ]; then
                cd "$target"
            fi
            ;;
    esac
}
```

### 3.4 go 命令

```bash
tp go [NAME]
tp g [NAME]
```

**参数:**
- `NAME` (可选): 书签名称

**行为:**
1. 记录当前工作目录到历史记录（用于 back 功能）
2. 如果 `NAME` 为空且非交互模式，输出错误
3. 查找对应书签
4. 如果路径不存在，输出错误
5. 更新 `last_used` 和 `use_count`
6. 输出绝对路径到 stdout

**交互模式:**
- 当 `NAME` 省略时，启用交互式选择
- 显示所有书签列表
- 支持模糊搜索过滤
- 键盘上下选择，回车确认

### 3.5 list 命令

```bash
tp list
tp ls
```

**行为:**
1. 读取所有书签
2. 按名称排序输出
3. 显示格式: `name    path    use_count`

**输出示例:**
```
NAME     PATH                     USES
──────   ──────────────────────   ────
work     ~/projects/work          42
home     ~/                       128
docs     /mnt/docs                 5
```

### 3.6 remove 命令

```bash
tp remove <NAME>
tp rm <NAME>
```

**参数:**
- `NAME` (必需): 要删除的书签名称

**行为:**
1. 查找对应书签
2. 确认删除 (除非使用 `--force`)
3. 从存储中删除
4. 保存配置文件

**选项:**
- `--force, -f`: 跳过确认直接删除

### 3.7 edit 命令

```bash
tp edit
tp e
```

**行为:**
1. 使用 `EDITOR` 环境变量指定的编辑器打开配置文件
2. 如果未设置，使用默认编辑器 (vim/nano/notepad)
3. 保存后验证配置文件格式

### 3.8 import 命令

```bash
tp import <FILE>
```

**参数:**
- `FILE` (必需): 要导入的文件路径

**行为:**
1. 读取导入文件
2. 支持 JSON 和 TOML 格式
3. 合并到现有书签 (同名覆盖)
4. 保存到配置文件

### 3.9 export 命令

```bash
tp export [FILE]
```

**参数:**
- `FILE` (可选): 导出目标文件，默认 stdout

**行为:**
1. 导出所有书签为 JSON 格式
2. 如果指定文件，写入文件

### 3.10 clean 命令

```bash
tp clean
```

**行为:**
1. 检查所有书签路径是否有效
2. 显示无效书签列表
3. 确认后删除
4. 支持 `--dry-run` 选项

### 3.11 shell-integration 命令

```bash
tp shell-integration [bash|zsh|fish|cmd]
```

**行为:**
1. 输出对应 shell 的集成代码
2. 用于用户添加到 shell 配置文件

## 4. 错误处理

### 4.1 错误类型

```rust
pub enumTpError {
    MarkNotFound(String),
    MarkAlreadyExists(String),
    InvalidMarkName(String),
    PathNotFound(PathBuf),
    PathNotDirectory(PathBuf),
    ConfigReadError(String),
    ConfigWriteError(String),
    IoError(String),
    NoHistoryError,          // 没有跳转历史
    FileManagerNotFound,     // 未找到文件管理器
}
```

### 4.2 退出码

| 退出码 | 含义 |
|--------|------|
| 0 | 成功 |
| 1 | 一般错误 |
| 2 | 书签未找到 |
| 3 | 路径无效 |
| 4 | 配置文件错误 |

## 5. 配置文件位置

统一使用 `~/.tp/marks.toml` 路径（跨平台一致）:

| 操作系统 | 实际路径 |
|----------|----------|
| Linux | `~/.tp/marks.toml` |
| macOS | `~/.tp/marks.toml` |
| Windows | `C:\Users\<user>\.tp\marks.toml` |

## 6. Shell 集成代码

### 6.1 Bash/Zsh 函数

```bash
function tp() {
    local target
    case "$1" in
        "")
            target=$(tp go)
            if [ -n "$target" ]; then
                cd "$target"
            fi
            ;;
        *)
            target=$(tp go "$1")
            if [ -n "$target" ]; then
                cd "$target"
            else
                echo "tp: bookmark '$1' not found" >&2
                return 1
            fi
            ;;
    esac
}
```

### 6.2 Fish 函数

```fish
function tp
    if test (count $argv) -eq 0
        cd (tp go)
    else
        set target (tp go $argv[1])
        if test -n "$target"
            cd "$target"
        else
            echo "tp: bookmark '$argv[1]' not found" >&2
            return 1
        end
    end
end
```

## 7. 技术栈

| 组件 | 库 |
|------|-----|
| CLI 解析 | clap |
| 序列化 | toml + serde |
| 路径处理 | std::path |
| 目录获取 | directories |
| 日期时间 | chrono |
| 模糊匹配 | fuzzy-matcher |
| 错误处理 | thiserror |

## 8. 文件结构

```
tp/
├── Cargo.toml
├── src/
│   ├── main.rs           # 程序入口
│   ├── cli.rs            # CLI 参数定义
│   ├── commands/
│   │   ├── mod.rs
│   │   ├── add.rs        # add 命令
│   │   ├── go.rs         # go 命令
│   │   ├── open.rs       # open 命令
│   │   ├── back.rs       # back 命令
│   │   ├── list.rs       # list 命令
│   │   ├── remove.rs     # remove 命令
│   │   ├── edit.rs       # edit 命令
│   │   ├── import.rs     # import 命令
│   │   ├── export.rs     # export 命令
│   │   ├── clean.rs      # clean 命令
│   │   └── shell.rs      # shell-integration 命令
│   ├── store.rs          # 数据存储
│   ├── mark.rs           # 书签数据结构
│   ├── error.rs          # 错误定义
│   ├── config.rs         # 配置路径
│   ├── history.rs        # 跳转历史管理
│   ├── shell.rs          # Shell 集成/文件管理器检测
│   └── interactive.rs     # 交互式选择
├── tests/
│   └── integration_tests.rs
├── README.md
├── DESIGN.md
└── LICENSE
```

## 9. 实现优先级

### Phase 1 - MVP
- add 命令
- go 命令
- back 命令
- open 命令
- list 命令
- 配置文件读写

### Phase 2 - 完善
- remove 命令
- edit 命令
- 错误处理
- 帮助信息

### Phase 3 - 增强
- 交互式选择模式
- shell 集成
- import/export
- clean 命令

## 10. 测试计划

### 单元测试
- store 模块: 读写、合并、删除
- mark 模块: 验证、转换
- 命令模块: 参数解析

### 集成测试
- 完整命令流程测试
- 配置文件格式测试
- Shell 集成测试
