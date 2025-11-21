# Deskfile CLI 版本需求说明书

## 概述
Deskfile CLI 是一个命令行工具，用于快速生成符合 freedesktop.org 规范的 .desktop 文件。该工具提供直观的命令行界面，帮助开发者和系统管理员轻松创建 Linux 桌面应用程序启动器。

## 功能需求

### 核心功能
1. **生成 .desktop 文件**
   - 支持基本字段：Name, Exec, Icon, Type
   - 支持可选字段：Comment, Categories, Keywords, StartupNotify 等
   - 支持自定义字段添加

2. **命令行参数解析**
   - 使用 clap 库提供完整的命令行参数支持
   - 支持短选项和长选项
   - 提供详细的帮助信息和使用示例

3. **文件验证**
   - 验证生成的 .desktop 文件格式正确性
   - 检查必需字段的完整性
   - 提供详细的错误提示信息

### 命令结构

#### 基本命令
```bash
deskfile create [OPTIONS] --name <NAME> --exec <EXEC> --icon <ICON>
```

#### 参数说明
- `--name, -n`: 应用程序名称（必需）
- `--exec, -e`: 可执行文件路径（必需）
- `--icon, -i`: 图标文件路径（必需）
- `--type, -t`: 应用程序类型（可选，默认: Application）
- `--comment, -c`: 应用程序描述（可选）
- `--categories`: 应用程序分类，逗号分隔（可选）
- `--keywords`: 搜索关键词，逗号分隔（可选）
- `--terminal, -T`: 是否在终端中运行（可选，默认: false）
- `--startup-notify`: 是否显示启动通知（可选，默认: true）
- `--output, -o`: 输出文件路径（可选，默认: ./<name>.desktop）
- `--install`: 安装到系统应用目录（可选）
- `--force`: 强制覆盖已存在文件（可选，与 --install 配合使用）
- `--validate`: 生成后验证文件（可选）

#### 示例用法
```bash
# 创建基本 .desktop 文件
deskfile create -n "MyApp" -e "/usr/bin/myapp" -i "/usr/share/icons/myapp.png"

# 创建带分类和关键词的 .desktop 文件
deskfile create -n "Text Editor" -e "/usr/bin/textedit" -i "text-editor" \
  --categories "Office,TextEditor" --keywords "text,editor,writing"

# 创建终端应用程序 .desktop 文件
deskfile create -n "Terminal App" -e "/usr/bin/termapp" -i "terminal" \
  --terminal true --comment "A terminal-based application"

# 指定输出路径并验证
deskfile create -n "MyApp" -e "/usr/bin/myapp" -i "myapp" \
  -o "~/Desktop/myapp.desktop" --validate

# 安装到系统应用目录
deskfile create -n "MyApp" -e "/usr/bin/myapp" -i "myapp" --install

# 强制安装到系统应用目录（覆盖已存在文件）
deskfile create -n "MyApp" -e "/usr/bin/myapp" -i "myapp" --install --force
```

## 技术需求

### 依赖库
- **clap**: 命令行参数解析
- **tracing**: 日志记录
- **tracing-subscriber**: 日志订阅器
- **anyhow**: 错误处理（建议添加）
- **serde**: 配置序列化（建议添加）

### 代码结构
```
src/
├── main.rs          # 程序入口
├── cli.rs           # 命令行参数定义
├── generator.rs     # .desktop 文件生成器
├── validator.rs     # 文件验证器
├── error.rs         # 错误定义
└── utils.rs         # 工具函数
```

### 错误处理
- 使用 anyhow 进行错误处理
- 提供用户友好的错误信息
- 区分用户错误和系统错误
- 支持详细的调试模式

## 非功能需求

### 性能要求
- 文件生成时间 < 100ms
- 内存使用 < 10MB
- 支持批量生成（未来扩展）

### 兼容性要求
- 支持 freedesktop.org 规范 v1.5
- 兼容主流 Linux 发行版
- 支持 UTF-8 编码

### 用户体验
- 清晰的命令行帮助信息
- 有意义的错误提示
- 支持交互式模式（未来扩展）
- 提供详细的使用示例

## 测试需求

### 单元测试
- 参数解析测试
- 文件生成测试
- 验证器测试
- 错误处理测试

### 集成测试
- 端到端命令测试
- 文件格式验证测试
- 不同 Linux 环境测试

## 部署需求
- 支持 Cargo 安装
- 提供预编译二进制文件
- 支持包管理器安装（未来）

## 系统安装功能

### 安装目录选择
工具会自动检测并选择最合适的系统应用目录：

1. **用户目录**（优先，无需特殊权限）：
   - `~/.local/share/applications/`

2. **系统目录**（需要root权限）：
   - `/usr/share/applications/`
   - `/usr/local/share/applications/`

### 权限管理
- 自动检测目录写入权限
- 优先选择用户可写的目录
- 提供清晰的权限错误提示

### 桌面数据库更新
安装完成后自动调用 `update-desktop-database` 更新系统桌面数据库，确保新安装的应用程序能立即在桌面环境中显示。

## 未来扩展
- 配置文件支持
- 模板系统
- 批量生成
- GUI 版本
- 国际化支持