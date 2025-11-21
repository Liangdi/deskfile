# Deskfile - .desktop 文件生成工具

## 项目概述
Deskfile 是一个用于生成 Linux .desktop 文件的专业工具，旨在简化桌面应用程序启动器的创建过程。该项目提供两种用户界面版本：命令行界面 (CLI) 和终端用户界面 (TUI)，满足不同用户群体的需求。

## 产品定位
- **目标用户**: Linux 应用程序开发者、系统管理员、高级用户
- **核心价值**: 简化 .desktop 文件创建过程，确保符合 freedesktop.org 规范
- **使用场景**: 应用程序打包、桌面环境集成、自定义启动器创建

## 版本说明

### CLI 版本
命令行界面版本，适合：
- 脚本化和自动化场景
- 高级用户和开发者
- 批量处理需求
- 服务器环境使用

详细需求参考: [`deskfile-cli.md`](docs/prd/deskfile-cli.md)

### TUI 版本
终端用户界面版本，适合：
- 交互式操作偏好用户
- 新手用户
- 可视化操作需求
- 桌面环境使用

详细需求参考: [`deskfile-tui.md`](docs/prd/deskfile-tui.md)

## 通用功能特性

### 支持的 .desktop 文件字段
- **必需字段**: Name, Exec, Icon, Type
- **常用字段**: Comment, Categories, Keywords, Terminal, StartupNotify
- **高级字段**: MimeType, StartupWMClass, Path, Actions
- **自定义字段**: 支持用户定义的额外字段

### 文件规范兼容性
- 完全兼容 freedesktop.org Desktop Entry Specification v1.5
- 支持主流 Linux 发行版（Ubuntu, Fedora, Arch, openSUSE 等）
- 兼容各大桌面环境（GNOME, KDE, XFCE, LXDE 等）

### 质量保证
- 实时字段验证
- 文件格式检查
- 错误友好提示
- 编码自动处理（UTF-8）

## 技术架构

### 核心技术栈
- **编程语言**: Rust (2024 edition)
- **CLI 框架**: clap (命令行解析)
- **TUI 框架**: cursive (终端界面)
- **日志系统**: tracing + tracing-subscriber
- **错误处理**: anyhow

### 项目结构
```
deskfile/
├── Cargo.toml              # Rust 项目配置
├── src/
│   ├── main.rs            # 程序入口
│   ├── cli.rs             # CLI 参数处理
│   ├── tui.rs             # TUI 界面逻辑
│   ├── generator.rs       # .desktop 文件生成器
│   ├── validator.rs       # 字段验证器
│   └── utils.rs           # 工具函数
├── docs/
│   └── prd/               # 产品需求文档
└── tests/                 # 测试文件
```

## 开发路线图

### 第一阶段 (MVP)
- [ ] CLI 版本基础功能实现
- [ ] 基本字段支持和验证
- [ ] 文件生成和保存
- [ ] 基础测试覆盖

### 第二阶段 (TUI 版本)
- [ ] TUI 界面框架搭建
- [ ] 交互式表单实现
- [ ] 文件浏览器集成
- [ ] 用户体验优化

### 第三阶段 (增强功能)
- [ ] 模板系统
- [ ] 配置文件支持
- [ ] 批量处理功能
- [ ] 国际化支持

### 第四阶段 (生态扩展)
- [ ] GUI 版本开发
- [ ] 插件系统
- [ ] 在线模板库
- [ ] 社区功能

## 质量标准

### 代码质量
- 100% 安全代码（Safe Rust）
- 完善的错误处理
- 完整的文档注释
- 单元测试覆盖率 > 80%

### 性能要求
- CLI 版本: 文件生成 < 100ms
- TUI 版本: 界面响应 < 50ms
- 内存占用: CLI < 10MB, TUI < 50MB
- 支持大文件处理（>1MB .desktop 文件）

### 用户体验
- 清晰的帮助文档
- 友好的错误提示
- 一致的交互设计
- 完善的示例和教程

## 发布和分发

### 安装方式
- **Cargo 安装**: `cargo install deskfile`
- **预编译二进制**: GitHub Releases
- **包管理器**: 各大 Linux 发行版仓库
- **源码编译**: 支持源码编译安装

### 平台支持
- **主要平台**: Linux (x86_64, aarch64)
- **测试平台**: Ubuntu 20.04+, Fedora 32+, Arch Linux
- **终端支持**: 支持 256 色和真彩色终端

## 贡献和维护

### 开源协议
- 采用 MIT 许可证
- 欢迎社区贡献
- 遵循 Rust 社区规范

### 维护策略
- 定期更新依赖
- 持续集成测试
- 安全漏洞响应
- 用户反馈处理

## 联系方式
- **项目主页**: GitHub 仓库
- **问题反馈**: GitHub Issues
- **功能建议**: GitHub Discussions
- **邮件联系**: 项目维护者邮箱