# 开发规范（Daily Reminder）

## 目标
- 统一前后端工程实践，确保可靠性、可维护性与一致性。
- 明确代码风格、模块划分、数据与时间处理、错误与日志，以及测试与发布流程。

## 通用原则
- 类型优先：前端使用 TypeScript 严格模式；后端所有公共结构必须有类型/结构体。
- 模块清晰：按“领域（domain）/应用（app）/基础设施（infra）”划分，避免杂糅。
- 循序渐进：先实现最小可用，再迭代完善；避免大而全的改动一次合入。
- 无隐式状态：前端状态集中管理并最小化；后端调度状态从数据库可重建。
- 隐私优先：数据仅本地存储；不上传；导出需明确用户确认。

## 前端规范（React + Ant Design + Vite）
- 组件
  - 使用函数组件与 Hooks；避免在组件内做复杂业务逻辑，抽出到 hooks 或 services。
  - 命名：组件 `PascalCase`；hooks `useXxx`；文件 `kebab-case.tsx`。
  - 尽量使用 Ant Design 组件与表单能力（Form、Input、Select、TimePicker、Modal、Table）。
  - 布局统一使用 Ant Design 布局组件（Layout、Space、Flex），避免自定义栅格系统。
- 状态
  - 轻量采用 Zustand 或组件局部状态；跨页面/全局配置进入独立 store。
  - 与后端的交互封装到 `services` 层，统一调用 Tauri `invoke`；不要在组件内直接 `invoke`。
- 表单
  - 统一使用 AntD Form，校验规则与文案集中；复杂校验用 `zod` 放在 `validators`。
  - 时间输入统一 `TimePicker` + `dayjs` 格式化；避免业务计算在前端执行。
- 样式
  - 首选 AntD 主题与 Token；必要时使用 `*.module.css`；禁止全局样式污染。
- 路由与页面
  - 页面组件放 `src/pages`；通用组件放 `src/components`；业务 hooks 放 `src/hooks`。
- 错误与加载态
  - 所有异步交互必须有加载态与错误提示；统一使用 AntD `message` 或 `notification`。
- 国际化
  - 文案集中到 `i18n`，默认中文；后续扩展按键值管理。

## 后端规范（Tauri + Rust）
- 模块结构
  - `src-tauri/src/` 下按 `app`（命令/入口）、`domain`（核心业务：调度/模型）、`infra`（DB/通知/托盘/自启/日志）划分。
- 异步与调度
  - 使用 `tokio`；禁止阻塞主线程；调度任务在独立异步任务中维护。
  - 规则解析与下一触发时间计算放 `domain/scheduler.rs`；所有时间计算考虑时区与 DST。
- 错误处理
  - 业务错误使用 `thiserror`；外层返回 `anyhow::Result<T>`；所有 `?` 保留上下文。
- 日志
  - 统一 `tracing`；分级：`info`（生命周期/状态变更）、`warn`（恢复/重试）、`error`（不可恢复）。
  - 禁止日志输出敏感数据（用户文案可输出，系统路径/配置值谨慎处理）。
- 数据访问
  - 使用 `sqlx` + SQLite；所有查询通过 `infra/db.rs`；使用迁移文件管理结构变更。
  - 事务封装公共操作（新增提醒 + 计算下一触发）。
- Tauri 命令
  - 所有命令在 `app/commands.rs` 注册；命令名使用 `snake_case`；输入输出结构必须 `serde` 序列化。
- 通知与托盘
  - 通知服务统一 `infra/notify.rs`；托盘菜单统一 `infra/tray.rs`；平台差异用特性或条件编译。

## 数据与时间
- 前端展示：仅使用 `dayjs` 做格式化；不得在前端计算下一触发时间。
- 后端计算：使用 `chrono`/`chrono-tz`；所有提醒存储 `timezone`；调度使用本地时间与规则一致性校验。
- DST 与补发：应用启动时对关闭期间的到期提醒按“补发策略”处理（记录并可选立即通知）。

## 错误与异常流程
- 前端：统一捕获服务层错误并转换为用户可读文案；组件内只展示。
- 后端：错误分层（数据层/领域层/接口层）；明确可重试与不可重试；对可重试任务设最大重试次数与退避。

## 测试与质量
- Rust
  - 单元测试覆盖调度规则、补发逻辑、Snooze 行为；数据库操作使用临时库或事务回滚。
  - 工具：`cargo test`、`clippy`、`rustfmt`；CI 必须通过。
- 前端
  - 使用 `Vitest` + `React Testing Library`；对表单校验、交互按钮、服务层调用进行测试。
  - `eslint` + `prettier` 必须通过；`tsc --noEmit` 不得报错。

## 代码风格与 Lint
- TypeScript：开启严格模式；禁止 `any`（必要时限局部并注释原因）；接口命名 `PascalCase`。
- 文件组织：每个模块暴露最小 API；禁止循环依赖；导出集中 `index.ts`。
- Rust：遵循 `rustfmt`；公共结构体字段带文档注释；模块内函数按用途分组。

## 代码规范
- 前端（TypeScript/React/AntD）
  - 命名
    - 组件与类型 `PascalCase`（示例：`ReminderForm`、`ReminderItem`、`ReminderItemProps`）。
    - 变量/函数 `camelCase`；常量 `UPPER_SNAKE_CASE`；枚举 `PascalCase`（成员 `SCREAMING_SNAKE_CASE` 或 `PascalCase`，保持项目一致）。
    - 事件处理函数 `handleXxx`；对外回调 `onXxx`；页面组件命名以 `Page` 结尾。
    - 文件命名：组件 `kebab-case.tsx`；工具与服务 `kebab-case.ts`。
  - 导入
    - 顺序：第三方库 → 别名/内部模块 → 相对路径；分组之间空行；避免深层次 `node_modules` 私有路径导入。
    - AntD 使用按需组件导入（直接 `import { Button, Form } from 'antd'`，保持 v5 tree-shaking）。
  - 组件与状态
    - 使用函数组件与 Hooks；尽量无状态组件，业务逻辑进入 `hooks`/`services`。
    - 受控表单：统一使用 AntD Form 管理；校验规则集中配置；错误反馈通过 `Form.Item` 与 `message`。
    - 谨慎使用 `useEffect`：依赖数组完整；副作用与数据计算分离；清理订阅与定时器。
    - 性能：在出现可见卡顿时使用 `useMemo`/`useCallback`；避免在渲染期间创建大量临时对象与匿名函数。
  - 可访问性与语义
    - 按照语义化标签优先；必要时使用 `aria-*` 与 `role`；表单元素需有标签与占位提示。
  - 导出
    - 工具/服务/hooks 优先使用命名导出；页面与顶层组件可使用默认导出；避免同文件混合默认与命名导出。
  - 异常与日志
    - 统一在 `services` 层捕获并转换用户文案；组件内只展示；`console.*` 仅限开发模式。

- 后端（Rust/Tauri）
  - 命名
    - 模块与函数 `snake_case`；类型/结构体/枚举 `PascalCase`；常量 `UPPER_SNAKE_CASE`；trait `PascalCase`。
    - 错误类型以 `Error` 结尾（示例：`SchedulerError`）。
  - 错误处理
    - 禁止在生产代码中使用 `unwrap!/expect!`；使用 `?` 传播错误并添加上下文（`anyhow::Context` 或自定义错误）。
    - 明确可恢复与不可恢复错误；对可恢复使用重试与退避；不可恢复记录日志并上报到 UI。
  - 并发与异步
    - 使用 `tokio`；禁止阻塞（不要使用 `std::thread::sleep`），统一 `tokio::time::sleep`。
    - 后台任务通过 `tokio::spawn`；使用取消与超时策略（`tokio::select!` + 取消信号）。
  - 数据库
    - 所有 SQL 使用参数化查询；避免字符串拼接；迁移文件管理结构变更；连接池统一封装。
  - 日志
    - 统一 `tracing` 结构化日志：包含关键字段（提醒 id、规则、时间戳）；禁用 `println!`。
  - 文档与注释
    - 公共 API 与结构体使用 `///` 文档注释；标注时间单位、时区与边界条件。

- 测试
  - 前端：测试文件命名 `*.test.ts(x)`；使用 RTL 以查询文本/角色为主，`data-testid` 作为兜底；断言语义化（`should do X when Y`）。
  - 后端：单元测试使用 `#[cfg(test)]` 与 `#[tokio::test]`（如需要）；计时相关使用 `tokio::time::pause/advance`；避免真实睡眠与不稳定依赖。

- 提交与格式化
  - 统一使用 `eslint`/`prettier` 与 `rustfmt`/`clippy`；提交前必须通过。
  - 提交信息遵循 `type(scope): summary`，附带原因与影响范围；避免“修复若干问题”类笼统信息。

## 中文注释规范
- 总则
  - 采用简体中文，术语保留英文原文并可加中文解释（例如：`Snooze（延迟提醒）`）。
  - 注释描述“意图、约束与边界”，不重复代码表面含义。
  - 与代码同步更新，禁止过期注释；涉及逻辑变更必须同时修订注释。
- 注释类型与位置
  - 文件头/模块注释：概述职责、依赖与约束，放在文件或模块顶部。
  - 文档注释（对外 API）：
    - TypeScript：使用 JSDoc `/** ... */`，描述参数、返回值、异常与副作用。
    - Rust：使用 `///` 文档注释；模块级使用 `//!` 说明整体设计与不变量。
  - 行内注释：使用 `//`，仅在逻辑复杂、边界处理、特殊兼容或性能权衡处标注，插入在语句上方或末尾适度。
- 语言与格式
  - 用词简洁准确，句式主动语态；避免“显然、容易看出”等主观表述。
  - 数值与单位明确：时间（毫秒/秒/分钟）、大小（MB/KB）、时区（`Asia/Shanghai`）。
  - 结构化信息使用列表或关键字前缀：`前置条件：`、`后置条件：`、`异常：`、`复杂度：`。
- 特殊约定
  - TODO 注释：`// TODO(username): 说明，优先级/截止时间（可选）`，并创建对应任务或 issue。
  - FIXME 注释：`// FIXME(username): 说明`，用于已知问题的临时绕过，需在近期修复。
  - 时区与 DST：涉及调度/时间计算的注释必须标注“时区来源、DST 处理策略与示例”。
  - 安全与隐私：注释中不得出现敏感信息（密钥、账号、真实路径）；如需示例使用占位符。
- 示例
  - TypeScript 文档注释：
    - `/** 计算下一次触发时间；输入为本地时间与规则。前置条件：rule 已校验；返回 UTC 时间戳。异常：规则不支持时抛出 Error。*/`
  - Rust 文档注释：
    - `/// 根据重复规则与时区计算下一触发时间（UTC）。复杂度：O(1)。注意：处理 DST 切换时可能产生同日两次或跳过。`

## UI 设计规范
- 基础原则
  - 统一使用 Ant Design v5 组件与设计 Token；尽量避免自定义样式与组件重复造轮子。
  - 信息层级清晰：标题→分组→内容→操作；避免在单页堆叠过多信息与操作。
  - 状态明确：加载、成功、失败、空状态、禁用，均需可视化反馈与文案说明。
- 主题与颜色
  - 使用 AntD 主题 Token（`colorPrimary`、`colorInfo`、`colorSuccess`、`colorWarning`、`colorError`）。
  - 语义用色先于品牌用色；避免红绿对比作为唯一辨识手段（增加图标或文本）。
  - 支持深色模式：遵循 AntD 暗色主题策略，确保对比度与可读性。
- 排版与间距
  - 字体大小与行高：默认 `fontSize` 与 `lineHeight` 使用 AntD Token；标题层级 `H1~H3` 控制在两级之内。
  - 间距统一使用 `Space`、`Flex` 与 Token（`padding`, `margin`, `spacing`）；组件间距以 8 的倍数为基准（8/16/24）。
  - 内容宽度：表单与阅读型内容建议最大宽度 720–960px；表格随容器自适应。
- 布局与导航
  - 使用 `Layout`、`Sider`、`Content` 组合；根据复杂度选择顶部导航或侧边导航，保持一致性。
  - 页面标题与面包屑：列表页显示标题与搜索/筛选；详情/编辑页显示面包屑或返回按钮。
- 表单规范
  - 使用 `Form` 统一管理；布局 `vertical` 优先，字段清晰分组；必填项标注与规则说明。
  - 时间输入：统一 `TimePicker`；格式展示 `HH:mm`；日期统一 `YYYY-MM-DD`；避免在前端进行业务时间计算。
  - 提交与重置：主按钮放左，辅助操作其右；禁用态与加载态明确；错误提示使用 `Form.Item` 与 `message`。
- 列表与表格
  - 列表使用 `List` 或卡片；表格使用 `Table`，列宽自适应+最小宽度，必要时开启水平滚动。
  - 列操作统一放在末列（`Edit`/`Delete`/更多）；批量操作置于表格顶部工具栏。
  - 空状态：使用 `Empty` 并提供创建或刷新操作入口。
- 反馈与状态
  - 轻量反馈使用 `message`（成功/警告/错误）；重要操作使用 `Modal` 确认；系统事件可用 `notification`。
  - 加载使用 `Spin` 或骨架屏 `Skeleton`；避免整页阻塞。
  - 错误呈现：明确问题与解决建议；保留重试入口；在开发模式记录详细信息。
- 交互与模式
  - 按钮层级：主按钮（主要操作）仅一个；次要与危险（`danger`）按钮区分颜色与位置。
  - 弹窗与抽屉：编辑与新增可使用 `Modal` 或 `Drawer`；避免多层弹窗。
  - 快捷操作：在通知中提供“完成”“Snooze”等动作，对应 UI 中也有入口。
- 图标与文案
  - 使用 `@ant-design/icons`；图标辅助而非替代文案；确保可读性与尺寸一致。
  - 文案简洁直接；按钮文案用动词短语（如“保存”“标记完成”“延迟 10 分钟”）。
- 响应式与适配
  - 优先桌面适配；必要处保证容器在 1024px 下可用；控件宽度在小屏不溢出。
  - 高 DPI 与缩放：避免固定像素依赖；图标与图片支持高清资源。
- 可访问性与国际化
  - 语义化标签优先；交互控件有可聚焦与键盘操作；必要时提供 `aria-*`。
  - 文案集中管理，默认中文；日期/时间格式统一；数字与单位书写规范。
- 平台与系统集成（Tauri）
  - 托盘菜单：提供打开主界面、免打扰开关、最近提醒预览；图标与文案一致。
  - 通知：动作按钮不多于 3 个；文案清晰；与应用内状态联动。
  - 开机自启设置：在设置页使用 `Switch` 呈现，附说明。

## 分支与提交（建议）
- 分支：`main`（稳定）、`dev`（集成）、`feature/*`（功能）
- 提交信息：`type(scope): summary`，例如 `feat(scheduler): add workdays rule`；附带问题说明与影响范围。
- PR 清单：通过测试、lint、说明变更、截图或日志片段（视变更类型）。

## 目录结构约定（建议）
- 前端：
  - `src/pages`、`src/components`、`src/services`、`src/hooks`、`src/styles`、`src/utils`
- 后端：
  - `src-tauri/src/app`、`src-tauri/src/domain`、`src-tauri/src/infra`、`src-tauri/migrations`

## 安全与隐私
- 不写入或上传任何云端；导出时提示用户并标注路径与内容范围。
- 禁止在日志中输出敏感配置或路径；调试信息需在开发模式。

## 性能与可靠性
- 调度队列初始化 O(n)；维护 O(log n)（如采用小顶堆）；上限合理，避免内存暴涨。
- 对长期运行的后台任务加入健康检查与自恢复（重启任务）。

## 发布与版本
- 版本语义化：`MAJOR.MINOR.PATCH`；里程碑结束进行 `MINOR` 增量。
- 构建：前端 `vite build`；桌面 `tauri build`；发布产物需附运行说明与系统需求。

## 环境要求
- Node.js（LTS）、Rust 工具链、`@tauri-apps/cli`。
- Windows 优先；后续兼容 macOS/Linux。