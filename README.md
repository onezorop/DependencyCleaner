# Dependency Cleaner

> 💡 **致谢声明**: 本工具基于 Qwen-Coder 大语言模型和 Qoder IDE 智能编程工具开发完成。如果这个工具对您有帮助，欢迎分享给更多有需要的开发者！

一个跨平台、高并发、可扩展的本地依赖缓存扫描与清理工具。

> 📖 **English Documentation**: [README_EN.md](README_EN.md)

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)
![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg)

## 🎯 项目目标

开发一个图形化桌面应用，用于快速扫描指定目录下的所有 Web 工程（或其他工程类型）中的依赖缓存目录（如 node_modules），列出其路径、大小、文件数等信息，并支持用户勾选后批量删除。

## ✨ 主要特性

- 🔍 **智能扫描**：高性能并发扫描，支持多种缓存目录类型
- 🗂️ **多类型支持**：node_modules、CMake build、Rust target 等
- 📊 **详细统计**：显示目录大小、文件数量等详细信息
- 🛡️ **安全删除**：智能路径检查，防止误删重要文件
- 🚀 **高性能**：基于 Rayon 的并行处理，支持大规模扫描
- 🖥️ **跨平台**：原生支持 macOS、Windows、Linux
- 📋 **用户友好**：简洁直观的图形界面
- 🌍 **多语言支持**：支持12种国际语言，自动检测系统语言

## 🛠️ 技术栈

- **GUI框架**: egui + eframe
- **并发模型**: rayon (CPU密集型) + tokio (异步任务)
- **文件系统**: walkdir + fs_extra
- **日志系统**: tracing + tracing-subscriber
- **构建工具**: cargo
- **测试框架**: cargo test + tempfile + assert_fs

## 📋 支持的语言

| 语言 | 代码 | 状态 |
|------|--------|--------|
| 英语 | en | ✅ 已支持 |
| 中文 | zh | ✅ 已支持 |
| 法语 | fr | ✅ 已支持 |
| 日语 | ja | ✅ 已支持 |
| 德语 | de | ✅ 已支持 |
| 西班牙语 | es | ✅ 已支持 |
| 意大利语 | it | ✅ 已支持 |
| 俄语 | ru | ✅ 已支持 |
| 韩语 | ko | ✅ 已支持 |
| 葡萄牙语 | pt | ✅ 已支持 |
| 阿拉伯语 | ar | ✅ 已支持 |
| 荷兰语 | nl | ✅ 已支持 |

## 📦 支持的缓存类型

| 类型 | 目录名 | 检测方式 | 状态 |
|------|--------|----------|------|
| Node.js | `node_modules` | 目录名匹配 | ✅ 已支持 |
| CMake | `build` | 存在 CMakeCache.txt 或 CMakeLists.txt | ✅ 已支持 |
| Rust | `target` | 父目录存在 Cargo.toml | ✅ 已支持 |

## 🚀 快速开始

### 安装要求

- Rust 1.70+
- 系统依赖（Linux需要额外GUI库）

### 编译运行

```bash
# 克隆项目
git clone <repository-url>
cd DependencyCleaner

# 编译运行
cargo run

# 发布版本编译
cargo build --release
```

### 运行测试

```bash
# 运行所有测试
cargo test

# 运行特定测试
cargo test test_directory_scanner

# 显示测试输出
cargo test -- --nocapture
```

## 📖 使用说明

### 基本操作

1. **选择根目录**：点击"选择根目录"按钮，选择要扫描的文件夹
2. **配置扫描类型**：勾选要扫描的缓存类型（node_modules、build、target）
3. **开始扫描**：点击"开始扫描"按钮，等待扫描完成
4. **查看结果**：在结果表格中查看找到的缓存目录
5. **选择删除**：勾选要删除的目录，点击"删除选中项"
6. **确认删除**：在确认对话框中确认删除操作

### 高级功能

- **详细日志**：启用"详细日志"查看详细的扫描和删除过程
- **进度监控**：实时查看扫描进度和状态
- **批量操作**：支持全选/清除选择等批量操作
- **安全防护**：自动检测危险路径，防止误删系统文件
- **多语言支持**：应用程序会自动检测系统语言并显示对应的界面语言
- **调试模式**：在调试版本中可在标题栏右侧手动切换语言

## 🏗️ 项目结构

```
src/
├── main.rs                 # 应用入口
├── app.rs                  # 主应用逻辑
├── types.rs                # 核心数据类型
├── scanner/                # 扫描器模块
│   ├── mod.rs
│   ├── scanner.rs          # 核心扫描逻辑
│   ├── types.rs            # 缓存类型定义
│   └── utils.rs            # 工具函数
├── ui/                     # 用户界面
│   ├── mod.rs
│   └── views.rs            # 界面组件
├── i18n/                   # 国际化模块
│   ├── mod.rs              # 语言管理器
│   └── locales.rs          # 翻译文件
├── task/                   # 后台任务管理
│   └── background.rs       # 任务管理器
└── logging/                # 日志系统
    └── mod.rs
```

## 🧪 测试覆盖

项目包含全面的测试覆盖：

- **单元测试**：34个测试用例，覆盖所有核心功能
- **集成测试**：端到端功能测试
- **性能测试**：并发扫描性能验证
- **安全测试**：路径安全检查验证

```bash
# 查看测试覆盖率
cargo test -- --show-output

# 测试特定模块
cargo test scanner::
cargo test ui::
cargo test task::
```

## 🔧 开发指南

### 添加新的缓存类型

1. 在 `src/scanner/types.rs` 中实现 `CacheDirectoryType` trait
2. 在 `DirectoryTypeManager::new()` 中注册新类型
3. 在 UI 中添加对应的复选框
4. 编写相应的测试

示例：
```rust
#[derive(Debug, Clone)]
pub struct NewCacheType {
    enabled: bool,
}

impl CacheDirectoryType for NewCacheType {
    fn name(&self) -> &str { "new_cache" }
    fn matches(&self, path: &Path) -> bool {
        // 实现匹配逻辑
    }
    // ... 其他方法
}
```

### 性能优化

- 扫描使用 `rayon::par_iter()` 并行处理
- 大小计算采用分层并行策略
- UI 更新通过异步消息传递，避免阻塞
- 内存使用优化，支持大规模目录扫描

## 📊 性能指标

- **扫描速度**：>1000目录/秒（基于硬件配置）
- **内存使用**：约50MB基础内存 + 扫描结果
- **响应时间**：UI保持<16ms响应时间
- **并发度**：自动根据CPU核心数调整

## 🛡️ 安全特性

- **路径验证**：防止删除系统关键目录
- **深度检查**：拒绝删除路径过浅的目录
- **名称验证**：只允许删除已知的缓存目录类型
- **确认机制**：删除前需要用户二次确认

## 🐛 故障排除

### 常见问题

1. **编译错误**：确保 Rust 版本 >= 1.70
2. **GUI显示问题**：Linux用户需要安装 `libgtk-3-dev`
3. **权限问题**：确保对目标目录有读取权限
4. **性能问题**：检查可用内存和CPU使用率

### 调试模式

```bash
# 启用详细日志
RUST_LOG=debug cargo run

# 运行特定测试
cargo test test_name -- --nocapture
```

## 🤝 贡献指南

欢迎贡献代码！请遵循以下步骤：

1. Fork 项目
2. 创建特性分支 (`git checkout -b feature/amazing-feature`)
3. 提交更改 (`git commit -m 'Add amazing feature'`)
4. 推送分支 (`git push origin feature/amazing-feature`)
5. 创建 Pull Request

### 代码规范

- 使用 `cargo fmt` 格式化代码
- 运行 `cargo clippy` 检查代码质量
- 确保所有测试通过 `cargo test`
- 为新功能添加对应测试

## 📜 许可证

本项目采用 MIT 许可证 - 查看 [LICENSE](LICENSE) 文件了解详情。

## 🗺️ 路线图

### v0.1 ✅
- [x] 支持 node_modules 扫描与删除
- [x] 基础 GUI 界面
- [x] 并发扫描实现

### v0.2 ✅
- [x] 日志系统
- [x] 完整测试覆盖
- [x] 多类型缓存支持
- [x] 12种语言国际化支持
- [x] 智能语言检测（macOS/Windows）

### v0.3 🔄
- [ ] 配置文件支持
- [ ] 扫描历史记录
- [ ] 更多缓存类型支持

### v1.0 📋
- [ ] 安装包制作
- [ ] 更多语言的翻译优化
- [ ] 插件系统

## 📞 联系方式

- 项目主页：[GitHub Repository]
- 问题反馈：[Issues]
- 功能建议：[Discussions]

---

**免责声明**：使用本工具删除文件前请确保已备份重要数据。作者不对数据丢失负责。