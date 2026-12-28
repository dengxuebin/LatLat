# LatLat

**面向 Windows 的现代化、灵活多窗格文件管理器。**

LatLat 是一个独立开发的 Windows 桌面文件管理器项目，源自 Grids。我们的方向是在保留 Windows Explorer 原生文件视图和文件操作体验的基础上，重点改进多窗格布局自由度、主题系统和工作区管理。

> **项目状态：早期开发（0.1.0）。** 在 `latlat/identity-migration` 分支中，程序包名、EXE 名称、窗口类、单实例标识、Explorer 集成名称和自动更新源已切换到 LatLat。若程序旁边还没有 `latlat.ini`，LatLat 会尝试读取旧的 `grids.ini`；后续设置写入 `latlat.ini`，不会移动、覆盖或删除原文件。旧的 `.grids` 和 `.qdr` 会话文件仍可打开；新会话使用 `.latlat` 扩展名。程序图标已经改为 LatLat 自有的多分辨率图标，由 `build.rs` 在构建时生成。内置配色包含 Classic、One Dark / One Light、Nord 和 Dracula，可从 View > Colour theme 选择，再用明暗按钮切换明暗版本。每个窗格的地址栏旁也增加了可见的刷新按钮，与 F5 作用相同。自由布局已开始接入：使用 `Ctrl+Alt+Num+` 可将当前窗格左右分割，`Ctrl+Alt+Num*` 可上下分割；拖动分割线可调整比例，双击可均分。分割时会保留已有 Explorer 视图，并把新布局保存到会话中。当前仍处于开发与 CI 验证阶段，关闭/合并窗格、布局对齐辅助、自定义主题导入导出和完整 DPI/多显示器验证尚未完成。版本标签匹配 Cargo 版本时，GitHub Actions 会自动发布更新器所需的 ZIP 和 SHA-256 校验文件；目前还没有发布正式版本。

## 项目目标

- **真正自由的多窗格布局：** 每个窗格可以独立定位和调整大小，而不再受统一列网格的限制。
- **可保存的工作区：** 为不同任务创建、命名、切换和恢复布局。
- **完整主题系统：** 内置 One Dark、Nord、Dracula 等主题，并支持自定义主题的导入与导出。
- **更顺手的导航：** 地址栏旁提供可见的刷新按钮，同时保留 F5 快捷键。
- **保留 Windows 原生体验：** 继续重视 Explorer 文件视图、右键菜单、拖放、复制、移动、重命名和撤销等能力。

以上是项目方向；尚未实现的项目请查看 [开发路线图](ROADMAP.md)。

## 当前代码基线

- 来源：[`efww/grids`](https://github.com/efww/grids)
- 导入基线：Grids 0.7.10
- 导入提交：[`68cf176`](https://github.com/efww/grids/commit/68cf1761539bbcd473d67cc10a74c395721f62f8)
- LatLat 开发版本：`0.1.0`
- 技术基底：Rust 与 Windows API，使用 Windows 原生 Explorer 视图。

默认布局和预设选择器仍兼容 Grids 的列优先网格；用户第一次执行自由分割后，工作区会转换为递归分割树。分割树使用窗格槽位保存布局，已有 Explorer 视图在新增窗格时保持不变；旧网格会话可转换为等价分割树，新树以 `layout_tree=v1:` 形式写入设置与命名会话。该功能已经接入窗格定位和分割线拖动，但仍需完成 Windows CI、实机交互与回归验证。

## 开发

请参阅 [开发环境与 upstream 配置](docs/DEVELOPMENT.md)，其中说明了如何克隆 LatLat、配置原始 Grids 仓库为本地 Git `upstream`，以及如何构建 Windows 程序。

## 项目文档

- [开发路线图](ROADMAP.md)
- [更新记录](CHANGELOG.md)
- [开发环境与 upstream 配置](docs/DEVELOPMENT.md)
- [自由窗格布局设计](docs/FREEFORM_LAYOUT.md)

## 许可证与来源

LatLat 当前基于 [Grids](https://github.com/efww/grids) 代码库开发，原始 MIT 许可证及其版权声明保留在 [LICENSE](LICENSE) 中。请在分发、修改或再发布相关代码时继续遵守该许可证。

LatLat 是独立开发项目，并非 GitHub 上的 Grids Fork；但本仓库保留了导入时的 Git 提交历史。有关原项目的更多信息，请访问 [Grids 上游仓库](https://github.com/efww/grids)。
