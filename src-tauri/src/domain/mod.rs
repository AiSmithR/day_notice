//! 领域模型：规则、提醒与设置。仅包含序列化与类型定义，供命令与调度使用。
use serde::{Deserialize, Serialize};

/// 重复规则类型，用于调度引擎解析与触发判定。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Rule {
    Daily,
    Workdays,
    Weekly,
    Monthly,
    Yearly,
}

/// 提醒实体，包含文案与重复规则等核心字段。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reminder {
    /// 唯一标识
    pub id: String,
    /// 标题文案
    pub title: String,
    /// 备注（可选）
    pub note: Option<String>,
    /// 重复规则
    pub rule: Rule,
    /// 日内时间（格式：HH:mm，本地时区）
    pub time_of_day: String,
    /// 每周规则的星期（1=周一 … 7=周日），其他规则为空
    pub weekday: Option<u8>,
    /// 每月规则的日（1–31），仅 Monthly 使用
    pub day_of_month: Option<u8>,
    /// 每年规则的月（1–12），仅 Yearly 使用
    pub month: Option<u8>,
    /// 是否启用（禁用后不参与调度与触发）
    pub enabled: bool,
}

/// 应用级设置（免打扰时段）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// 是否开启免打扰
    pub dnd_enabled: bool,
    /// 免打扰开始时间（HH:mm）
    pub dnd_start: Option<String>,
    /// 免打扰结束时间（HH:mm）
    pub dnd_end: Option<String>,
    /// 每月边界策略：skip（跳过）/ rollover_end（顺延至月末）
    pub monthly_edge_strategy: Option<String>,
    /// 闰年 2-29 边界策略：skip（跳过）/ rollover_feb28（顺延至 2-28）
    pub yearly_feb29_strategy: Option<String>,
    pub global_snooze_until: Option<i64>,
}