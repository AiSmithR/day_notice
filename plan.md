# 每日提醒项目：开发计划与技术栈

## 项目目标
- 提供“每日提醒”桌面应用，支持固定时间提醒、重复规则、Snooze、免打扰、系统托盘常驻与开机自启。
- 可靠触发与补发：应用重启后不漏发；支持时区与夏令时（DST）。
- 数据本地化存储与可导出，优先支持 Windows，后续可扩展 macOS/Linux。

## 功能范围
- 提醒管理：创建/编辑/删除、启用/停用、搜索与筛选。
- 重复规则：每天、工作日、每周（选周几）、每月/自定义（扩展阶段）。
- 通知交互：系统通知弹出、动作按钮（完成、延迟5/10/30分钟）。
- 调度与恢复：后台常驻；应用启动时加载并计算下一次触发；漏发补发策略。
- 系统集成：系统托盘菜单、开机自启、单实例；免打扰时段。
- 数据统计：近7天触发与完成率（扩展阶段）。

## 架构概览
- 前端 React：UI 与用户交互，调用 Tauri 命令进行数据与系统操作。
- 后端 Rust（Tauri）：调度引擎、通知服务、持久化、系统托盘、自启、日志。
- 数据持久化：SQLite + 迁移；模型面向“提醒”“执行记录”“设置”。
- 调度模型：基于 tokio 定时器与规则解析，维护内存中的下一触发队列并与数据库一致。

## 技术栈
- 应用框架：
  - Tauri 2（桌面壳与跨端系统能力、前后端桥接）。
  - React 18 + TypeScript 5（组件化开发，Vite 5 构建）。
- 前端：
  - UI 组件：Ant Design v5。
  - 状态管理：Zustand（轻量）或 Redux Toolkit（如需更复杂流转）。
  - 数据与缓存：React Query（可选）或轻量封装 `@tauri-apps/api` 调用。
  - 表单与校验：react-hook-form + zod。
  - 时间处理：dayjs（仅用于展示与格式化）。
- 后端（Rust）：
  - tauri、tokio、serde、chrono/chrono-tz（时间与时区）。
  - 数据库：sqlx + SQLite（迁移与异步访问）。
  - 插件：
    - tauri-plugin-notification（系统通知）。
    - tauri-plugin-autostart（开机自启）。
    - tauri-plugin-single-instance（单实例）。
    - tauri-plugin-log（日志）。
    - tauri-plugin-store（可选，轻量 KV）。
  - 错误与日志：thiserror/anyhow、tracing。
- 测试与质量：
  - Rust：cargo test（调度与规则单元测试），insta 快照测试（可选）。
  - 前端：Vitest + React Testing Library；eslint + prettier；Rust 侧 clippy + rustfmt。

## 关键模块
- 调度引擎：解析重复规则、计算下一触发时间、支持 Snooze 与补发、持久化下一触发。
- 通知服务：系统通知封装，动作按钮事件与托盘交互。
- 数据层：SQLite 表结构与迁移；事务确保一致性；导入/导出。
- 系统集成：托盘菜单（免打扰开关、下一提醒预览）、开机自启、单实例。
- 前端 UI：提醒列表、创建/编辑页、设置页、统计页（扩展）。
- 容错与恢复：启动时对“上次关闭至今”的到期提醒进行补发或记录。

## 数据模型（建议）
- reminders：id, title, note, time_of_day, rule（daily/workdays/weekly/...）, timezone, enabled, created_at, updated_at。
- fire_logs：id, reminder_id, scheduled_at, fired_at, action（completed/snoozed/skipped）, snooze_minutes。
- settings：id, do_not_disturb（time range）, autostart_enabled, locale, sound_enabled。

## 开发里程碑
- M1 原型（1–2 天）：Tauri+React 骨架；AntD 表单创建提醒；能触发系统通知；托盘最小化。
- M2 调度（3–5 天）：每日/工作日规则；tokio 定时器；漏发补发；SQLite 持久化与迁移；基础 CRUD 命令。
- M3 体验（2–3 天）：Snooze/完成动作；列表/搜索/筛选；设置页（自启/免打扰/声音）；通知动作打通。
- M4 稳定（2–3 天）：单元测试覆盖；日志与错误处理；打包发布（Windows）。
- M5 扩展：每周/每月/自定义规则；统计页；导入/导出。

## 当前进展（截至 2025-11-18）
- 基础架构：完成 Tauri v2 + React 骨架；单实例插件启用；主窗口启动显示并聚焦；托盘集成（点击/双击显示并聚焦）。
- 提醒管理：新增/删除/编辑与列表展示；支持每天/工作日/每周/每月/每年规则；支持启用/禁用开关、标题搜索与规则筛选。
- 调度与触发：30s 轮询与同分钟去重；免打扰时段生效；启动补发逻辑完成；调度器尊重 Snooze（延迟 N 分钟期间不触发）；每月/每年边界策略（`monthly_edge_strategy`、`yearly_feb29_strategy`）生效。
- 数据持久化：迁移规范化（`sqlx::migrate!`）；新增迁移 `04_add_fire_actions.sql`（动作与延迟分钟）与 `05_add_reminders_enabled.sql`（启用开关）。
- 命令层：新增 `complete_reminder`、`snooze_reminder`、`set_reminder_enabled`、`update_reminder`；`next_reminder_preview` 忽略处于延迟中的提醒。
- 通知与历史：前端弹窗提供完成/延迟操作并调用后端；历史页展示动作与延迟分钟，支持标题搜索与按动作筛选。
- 托盘增强：显示下一提醒预览与免打扰状态；托盘“暂停提醒 5/10/30 分钟”直接作用于“下一提醒”；预览与调度均忽略处于延迟中的提醒。
- 环境检测优化：重构为基于 Tauri 内部标志的 runtime 函数，消除桌面环境误判；修复 React 初始化错误。
- 错误边界集成：在根组件添加错误边界，防止组件异常导致白屏；提供重新加载按钮。
- UI 布局优化：固定左侧菜单栏，实现右侧内容区独立滚动；解决侧边栏随内容滑动问题。
- 稳定性与测试：新增调度与边界相关单元测试（9 通过）；构建、测试与前端打包验证通过。

## 里程碑进度
- M1 原型：已完成。
- M2 调度：每日/工作日/每周/每月/每年规则、边界策略、SQLite 持久化、基础命令与启动补发均已完成；迁移机制已规范化为 `src-tauri/migrations`。
- M3 体验：完成/延迟动作打通；列表搜索/筛选与启用开关；设置页（自启/免打扰/边界策略）；托盘预览与延迟；历史页动作展示与筛选——已基本完成。
- M4 稳定：进行中（单元测试已覆盖关键路径，日志通过 `tauri-plugin-log`，后续补充集成测试与更细日志）。
- M5 扩展：未开始。

## 下一步计划（优先级）
- 体验细节（中）：托盘延迟后发送系统通知反馈；历史页支持更多排序（按时间/动作）。
- 全局延迟（中）：如需“全局 Snooze”，在设置中增加全局暂停字段，并在调度器统一判断。
- 测试与质量门（中）：
  - Rust：补充集成测试（延迟后预览与调度一致性、启用状态影响触发）；启用 `clippy` 与 `rustfmt`。
  - 前端：Vitest/RTL 覆盖表单编辑、启用开关、筛选；`eslint` 与 `tsc --noEmit` 保持通过。
- 性能与稳健性（低）：历史分页与索引优化；长期运行的调度健康检查与自恢复。
- 发布与打包（中）：Windows 包构建与版本说明，校验单实例与托盘交互在安装版下的行为。
 - 主题切换（中）：支持亮/暗主题切换，设置页提供开关，前端持久化并在全局生效。

## 实施任务拆解（文件路径与验收标准）
- 每月/每年重复规则
  - 领域模型：在 `src-tauri/src/domain/mod.rs` 扩展 `Rule` 枚举（`Monthly`、`Yearly`）；为 `Reminder` 增加字段用于规则参数（例如 `day_of_month?: u8`、`month?: u8`）。
  - 数据层与迁移：在 `src-tauri/src/infra/db.rs` 增加相应列并通过迁移文件创建/升级；为查询接口兼容新字段。
  - 调度器：在 `src-tauri/src/infra/scheduler.rs` 增加每月/每年的触发判断；边界处理：
    - 每月：当选择 29/30/31 时，对不含该日期的月份采用“顺延/跳过”策略（默认跳过，可在设置中扩展策略）。
    - 每年：处理 `2-29`（闰年）与 DST 切换；本地时区计算。
  - 命令层：在 `src-tauri/src/app/commands.rs` 扩展创建/列表命令的输入输出结构，传递新字段。
  - 前端：在 `src/pages/reminders-page.tsx` 表单增加 `monthly/yearly` 选项与对应字段（`day_of_month`、`month`）；服务 `src/services/reminders.ts` 适配；列表展示新规则。
  - 验收：
    - 可创建并展示每月/每年的提醒；调度按本地时区在指定时间触发。
    - 非法日期（如部分月份的 31 日）按策略处理；`2-29` 在非闰年不触发。
    - 触发历史正确记录；通知弹窗与托盘入口保持一致。
- 通知动作打通
  - 后端：在 `src-tauri/src/app/commands.rs` 增加命令（`complete_reminder`、`snooze_reminder`）；在 `src-tauri/src/infra/db.rs` 为 `fire_logs` 增加列 `action` 和 `snooze_minutes`（迁移脚本）；触发完成/延迟时写入日志。
  - 前端：在 `src/main.tsx` 的 `reminder:fire` 监听中弹出操作入口（按钮或 Modal），不支持通知按钮的平台采用托盘/应用内 Modal 替代。
  - 验收：触发后可选择“完成/延迟”，操作正确落库并影响后续调度（延迟 N 分钟期间不再提醒）。
- 列表搜索与筛选
  - 后端：在 `reminders` 增加 `enabled` 列与相关命令；支持按标题/规则/星期的查询参数（可选）。
  - 前端：在 `src/pages/reminders-page.tsx` 增加搜索框与筛选项，表格增加启用/停用开关，展示每周规则的星期文案。
  - 验收：搜索/筛选响应迅速；启用/停用能影响调度与显示。
- 单实例与托盘增强
  - 后端：在 `src-tauri/Cargo.toml` 引入 `tauri-plugin-single-instance` 并在 `src-tauri/src/main.rs` 注册；第二实例启动时将现有主窗口 `show+set_focus`。
  - 前端：在 `src/main.tsx` 托盘菜单展示下一提醒预览与当前免打扰状态；双击图标 `show+setFocus`（已完成）。
  - 验收：双击应用或重复启动不会产生多实例，托盘显示状态准确且操作可用。
- 迁移机制
  - 后端：新增目录 `src-tauri/migrations` 管理 SQL；在 `src-tauri/src/infra/db.rs` 使用 `sqlx::migrate!` 执行迁移；移除运行时 `ALTER TABLE` 路径。
  - 验收：全新安装和升级均能自动应用最新结构，历史数据不丢失。
- 日志与错误处理
  - 后端：集成 `tracing` + `tauri-plugin-log`；在 `src-tauri/src/main.rs` 初始化；为调度、DB、命令增加关键日志与错误上下文。
  - 前端：统一服务层错误处理并给出用户提示（`message`/`notification`）。
  - 验收：日志包含关键路径与错误定位信息，无敏感数据泄露。
- 测试与质量门
  - 后端：在 `src-tauri/src/domain` 与 `src-tauri/src/infra` 增加单元测试，覆盖每日/工作日/每周规则、补发逻辑、Snooze；启用 `clippy` 与 `rustfmt`。
  - 前端：为 `src/pages/*` 和 `src/services/*` 增加 Vitest/RTL 测试；确保 `eslint` 与 `tsc --noEmit` 通过。
  - 验收：所有测试与静态检查通过，核心逻辑具备覆盖率。
- 设置页同步
  - 前端：在 `src/pages/settings-page.tsx` 监听 `settings:changed` 并更新 Form 值；保存后即时反馈。
  - 验收：多入口更新设置时，页面展示能实时一致。
- 性能与稳健性
  - 后端：调度器健康检查与自恢复；必要索引补充（历史分页与过滤）。
  - 前端：延迟读取与缓存（已对设置缓存）；避免不必要的 RPC。
  - 验收：长时间运行稳定，交互流畅。

## 每月/每年提醒：详细实施计划
- 范围与策略
  - 每月（Monthly）：支持选择 `day_of_month`（1–31），在本地时区的指定时间触发；当月份不包含该日（如 31/30/29）时，默认“跳过”该月（后续可扩展“顺延至月末”策略）。
  - 每年（Yearly）：支持选择 `month`（1–12）与 `day_of_month`（1–31）；当选择 `2-29` 时仅在闰年触发，默认非闰年跳过（后续可扩展“顺延至 2-28”策略）。
  - 时区与 DST：全部使用本地时区计算；遇到 DST 切换的模棱两可本地时间，取较早时间；遇到不存在的本地时间（夏令时前跳）则按 `and_utc()` 兜底。

- 数据模型与迁移
  - 领域模型：`src-tauri/src/domain/mod.rs`
    - `Rule` 增加 `Monthly`、`Yearly`。
    - `Reminder` 增加 `day_of_month?: u8`、`month?: u8` 字段（仅在对应规则下使用）。
  - 数据库：`src-tauri/migrations/*`
    - 新增列：`ALTER TABLE reminders ADD COLUMN day_of_month INTEGER`、`ALTER TABLE reminders ADD COLUMN month INTEGER`。
    - 初始默认值为空；旧数据不受影响。
    - 采用 `sqlx::migrate!` 执行；移除运行时 `ALTER TABLE` 分支，统一迁移管理。
  - 回滚策略：保留旧列与兼容解析；如需回滚，迁移编号递减并撤销新增列（谨慎，需数据备份）。

- 后端调度逻辑
  - 位置：`src-tauri/src/infra/scheduler.rs`
    - 解析当前本地日期 `year/month/day` 与分钟 `HH:mm`。
    - 每月规则：`now.day() == day_of_month && key == time_of_day`；当 `day_of_month` 在该月不存在，跳过。
    - 每年规则：`now.month() == month && now.day() == day_of_month && key == time_of_day`；`2-29` 非闰年跳过。
    - 启动补发：当日 `scheduled_ts < now` 且 `has_fired_since(scheduled_ts)` 为假时补发。
    - 保持免打扰判定逻辑：在触发前检查 DND，命中则不发出事件。

- 命令层接口
  - 位置：`src-tauri/src/app/commands.rs`
    - `ReminderInput/ReminderDto` 增加 `day_of_month`、`month`；`parse_rule` 支持 `monthly/yearly`。
    - `create_reminder` 将新字段传递至 DB；`list_reminders` 返回新字段。
    - 输入校验：`day_of_month` 在 1–31；`month` 在 1–12；不匹配规则时报错。

- 数据访问层
  - 位置：`src-tauri/src/infra/db.rs`
    - 读写新增列：`day_of_month`、`month`；模型转换时将 `Option<i64>` 转为 `Option<u8>`。
    - 迁移后删除运行时列探测与 `ALTER`，统一 `migrations`。
    - 索引评估：如按 `month/day_of_month/time_of_day` 过滤需新增复合索引（当前按扫描处理，后续视规模优化）。

- 前端表单与展示
  - 位置：`src/pages/reminders-page.tsx`
    - 表单 `rule` 增加 `monthly`、`yearly`；相应显示 `day_of_month`、`month` 字段。
    - 校验与提示：字段范围与必填；不同规则的动态显示与校验。
    - 列表展示：规则字段在 `monthly/yearly` 时展示形如 `monthly(每月第 N 日)`、`yearly(M 月第 N 日)`。
  - 服务层：`src/services/reminders.ts`
    - 适配新增字段的序列化与反序列化。

- 测试与验收
  - Rust 单元测试：`src-tauri/src/infra/scheduler.rs`/`src-tauri/src/domain`（新增测试模块）
    - 每月 31 日在 4 月不触发；每月 30 日在 2 月不触发。
    - 每年 2-29 在非闰年不触发，闰年触发。
    - 启动补发与 `has_fired_since` 正确去重。
    - DST 切换日，模棱两可时间选择较早时间。
  - 前端测试：`src/pages/reminders-page.tsx`、`src/services/reminders.ts`
    - 表单规则切换与校验；服务层参数传递正确。
  - 验收标准：
    - 可创建/展示每月与每年提醒；在本地时区按指定时间触发并记录历史。
    - 非法日期按策略处理且无异常；通知与托盘入口一致。

- 风险与权衡
  - 迁移风险：生产数据列新增需备份；提供回滚方案与版本标记。
  - 时间边界：大小月与闰年；DST 切换；本地时间与 UTC 转换差异。
  - 复杂度：调度 O(n) 扫描仍可接受；如数据规模增长，考虑规则索引与预计算下一触发。

 - 时间表（工作日）
  - D1：领域模型与迁移定义，完成 `sqlx::migrate!` 引入与验证。
  - D2：DB 层与命令层适配，后端调度逻辑实现与启动补发覆盖。
  - D3：前端表单与服务层改造，列表展示与校验完善。
  - D4：测试与验收，补充日志与文档；准备发布说明。

## 主题切换：详细实施计划
- 范围与目标
  - 支持在应用内切换亮/暗主题；默认遵循用户上次选择。
  - 影响范围：Ant Design 组件配色与布局背景；托盘与系统通知不受主题影响。
- 技术方案
  - 前端：使用 AntD v5 `ConfigProvider` 的 `theme.algorithm` 切换 `defaultAlgorithm/darkAlgorithm`。
  - 设置页：增加“暗色主题”开关，切换即刻生效；使用 `localStorage('themeMode')` 持久化。
  - Sider：`theme` 属性与全局算法保持一致，以获得一致的导航配色。
- 验收标准
  - 切换后各页面配色一致、文字可读；Sider/Modal/表格等组件配色正确。
  - 重启应用后仍保持用户选择。
  - 无引入闪烁与布局异常。
- 风险与权衡
  - 不同主题下个别组件的定制样式可能需要微调；优先不做过度自定义，采用 AntD 默认 token。


## 风险与权衡
- 后台常驻：桌面应用需托盘常驻或自启以保证准时触发。
- 时区与 DST：规则计算在后端（chrono/chrono-tz）；前端只做展示，避免误差。
- 通知差异：统一最小交互集合，根据平台能力做条件增强。

## 环境与运行
- 依赖：Node.js、Rust 工具链、@tauri-apps/cli。
- 开发：
  - 前端：`npm run dev`
  - 联调（Tauri + 前端）：`npm run tauri:dev`
  - 构建：前端 `npm run build`；桌面包 `npm run tauri:build`

## 未来扩展
- 云同步选项（隐私优先：默认本地；可选端到端加密）。
- 自定义提醒声音与静音策略；快捷键唤起。
- 高级重复规则（RRule）与节假日跳过策略。