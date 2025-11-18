# 每日提醒（Daily Reminder）

一个基于 Tauri 2 + React 18 + TypeScript 5 的桌面应用，提供每日提醒、延迟（Snooze）、完成记录、系统托盘常驻与开机自启等能力。优先支持 Windows 平台。

## 功能特性
- 提醒管理：创建/编辑/删除、启用/停用、标题搜索与规则筛选
- 重复规则：每天、工作日、每周、每月、每年（含边界策略）
- 通知交互：系统通知弹出，提供“完成/延迟 N 分钟”操作
- 调度与补发：启动后补发漏触发提醒；免打扰时段生效；延迟期间不再触发
- 托盘集成：下一提醒预览、免打扰状态展示、快速暂停 5/10/30 分钟

## 环境要求
- Node.js ≥ 18
- Rust 工具链（stable）与 Cargo
- Windows（推荐）：MSVC/Visual Studio Build Tools（Tauri 要求）

## 快速开始
1. 安装依赖
   ```bash
   npm install
   ```
2. 桌面联调（Tauri + 前端）
   ```bash
   npm run tauri:dev
   ```
3. 仅前端预览（功能受限，创建提醒等桌面能力不可用）
   ```bash
   npm run dev
   ```
4. 构建桌面安装包（Windows）
   ```bash
   npm run tauri:build
   ```

## 目录结构
```text
.
├─ src/                       前端源代码（React + TS）
│  ├─ App.tsx                应用布局与错误边界
│  ├─ pages/
│  │  ├─ reminders-page.tsx  提醒列表与创建/编辑
│  │  ├─ history-page.tsx    历史记录与筛选
│  │  └─ settings-page.tsx   设置（免打扰/自启/边界策略）
│  └─ services/              与后端命令交互的封装
├─ src-tauri/                 后端（Rust/Tauri）
│  ├─ src/
│  │  ├─ app/commands.rs     Tauri 命令：创建/更新/完成/延迟等
│  │  ├─ domain/mod.rs       领域模型：提醒与规则
│  │  ├─ infra/db.rs         数据访问（sqlx/SQLite）
│  │  └─ infra/scheduler.rs  调度与补发逻辑
│  └─ migrations/            数据库迁移脚本（sqlx::migrate!）
├─ package.json               前端脚本与依赖
└─ Cargo.toml                 Rust 依赖与插件
```

## 技术栈
- 前端：React 18、TypeScript 5、Vite 5、Ant Design v5
- 后端：Tauri 2、tokio、sqlx（SQLite）、chrono/chrono-tz
- 插件：
  - 单实例、托盘、通知、开机自启、日志（`tauri-plugin-single-instance`、`tauri-plugin-notification`、`tauri-plugin-autostart`、`tauri-plugin-log`）

## 使用说明
- 在“提醒”页面创建新的提醒，选择重复规则与触发时间
- 通知弹出后可选择“完成”或“延迟 N 分钟”；延迟期间不会再次提醒
- 历史页面可查看触发、完成与延迟记录，并支持筛选/搜索
- 设置页面可配置免打扰、自启与边界策略

## 注意事项
- 环境检测：应用使用 Tauri 运行时标志进行判断；在浏览器预览环境中，创建提醒等桌面能力不可用（界面会提示“当前为浏览器预览”）
- 稳定性：前端集成错误边界，组件异常时展示可恢复的降级页面，支持一键“重新加载”
- 数据存储：本地 SQLite，随应用安装路径与用户数据目录存放

## 开发脚本
- 开发服务器：`npm run dev`
- 桌面联调：`npm run tauri:dev`
- 构建前端：`npm run build`
- 构建桌面包：`npm run tauri:build`

## 许可
- 暂未指定开源许可。如需开源，请在根目录添加 LICENSE 并更新本说明。