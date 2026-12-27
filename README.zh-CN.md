# LatLat

**面向 Windows 的现代化、灵活多窗格文件管理器。**

LatLat 是一个独立开发的 Windows 桌面文件管理器项目，源自 Grids。我们的方向是在保留 Windows Explorer 原生文件视图和文件操作体验的基础上，重点改进多窗格布局自由度、主题系统和工作区管理。

> **项目状态：早期开发。** 当前仓库是 Grids 0.7.10 的导入基线。本文档更新了 LatLat 的项目定位，但程序运行时的名称、图标、设置路径和自动更新地址尚未完成迁移。

## 项目目标

- **真正自由的多窗格布局：** 每个窗格可以独立定位和调整大小，而不再受统一列网格的限制。
- **可保存的工作区：** 为不同任务创建、命名、切换和恢复布局。
- **完整主题系统：** 内置 One Dark、Nord、Dracula 等主题，并支持自定义主题的导入与导出。
- **更顺手的导航：** 地址栏旁提供可见的刷新按钮，同时保留 F5 快捷键。
- **保留 Windows 原生体验：** 继续重视 Explorer 文件视图、右键菜单、拖放、复制、移动、重命名和撤销等能力。

以上是项目方向；尚未实现的项目请查看 [开发路线图](ROADMAP.md)。

## 当前代码基线

- 来源：[`efww/grids`](https://github.com/efww/grids)
- 基线版本：Grids 0.7.10
- 导入提交：[`68cf176`](https://github.com/efww/grids/commit/68cf1761539bbcd473d67cc10a74c395721f62f8)
- 技术基底：Rust 与 Windows API，使用 Windows 原生 Explorer 视图。

当前布局模型仍然是 Grids 的列优先结构，并非 LatLat 计划中的自由定位布局。

## 开发

请参阅 [开发环境与 upstream 配置](docs/DEVELOPMENT.md)。其中说明了如何克隆 LatLat，以及如何将原始 Grids 仓库配置为本地 Git 的 `upstream` 远程。

## 项目文档

- [开发路线图](ROADMAP.md)
- [更新记录](CHANGELOG.md)
- [开发环境与 upstream 配置](docs/DEVELOPMENT.md)

## 许可证与来源

LatLat 当前基于 [Grids](https://github.com/efww/grids) 代码库开发，原始 MIT 许可证及其版权声明保留在 [LICENSE](LICENSE) 中。请在分发、修改或再发布相关代码时继续遵守该许可证。

LatLat 是独立开发项目，并非 GitHub 上的 Grids Fork；但本仓库保留了导入时的 Git 提交历史。有关原项目的更多信息，请访问 [Grids 上游仓库](https://github.com/efww/grids)。
