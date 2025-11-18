//! 命令层：向前端暴露的 Tauri 命令，负责输入校验与模型转换。
use tauri::{command, State, Emitter};
use serde::{Deserialize, Serialize};
use crate::{domain::{Reminder, Rule, Settings}, AppState};
use chrono::{Local, Timelike, Datelike};

#[derive(Debug, Deserialize)]
pub struct ReminderInput {
    pub title: String,
    pub note: Option<String>,
    pub rule: String,
    pub time_of_day: String,
    pub weekday: Option<u8>,
    pub day_of_month: Option<u8>,
    pub month: Option<u8>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateReminderInput {
    pub id: String,
    pub title: String,
    pub note: Option<String>,
    pub rule: String,
    pub time_of_day: String,
    pub weekday: Option<u8>,
    pub day_of_month: Option<u8>,
    pub month: Option<u8>,
}

#[derive(Debug, Serialize)]
pub struct ReminderDto {
    pub id: String,
    pub title: String,
    pub note: Option<String>,
    pub rule: String,
    pub time_of_day: String,
    pub weekday: Option<u8>,
    pub day_of_month: Option<u8>,
    pub month: Option<u8>,
    pub enabled: bool,
}

fn to_dto(r: Reminder) -> ReminderDto {
    let rule = match r.rule { Rule::Daily=>"daily".to_string(), Rule::Workdays=>"workdays".to_string(), Rule::Weekly=>"weekly".to_string(), Rule::Monthly=>"monthly".to_string(), Rule::Yearly=>"yearly".to_string() };
    ReminderDto{ id: r.id, title: r.title, note: r.note, rule, time_of_day: r.time_of_day, weekday: r.weekday, day_of_month: r.day_of_month, month: r.month, enabled: r.enabled }
}

fn parse_rule(s: &str) -> Rule { match s { "daily"=>Rule::Daily, "workdays"=>Rule::Workdays, "weekly"=>Rule::Weekly, "monthly"=>Rule::Monthly, "yearly"=>Rule::Yearly, _=>Rule::Daily } }

/// 列出所有提醒（用于列表展示）。
#[command]
pub async fn list_reminders(state: State<'_, AppState>) -> Result<Vec<ReminderDto>, String> {
    state.db.list_reminders().await.map(|v| v.into_iter().map(to_dto).collect()).map_err(|e| e.to_string())
}

/// 创建提醒，输入为前端表单。
#[command]
pub async fn create_reminder(input: ReminderInput, state: State<'_, AppState>) -> Result<ReminderDto, String> {
    if input.rule == "monthly" {
        if let Some(d) = input.day_of_month { if !(1..=31).contains(&d) { return Err("day_of_month 必须在 1..=31".into()) } } else { return Err("monthly 规则必须提供 day_of_month".into()) }
    }
    if input.rule == "yearly" {
        if let Some(m) = input.month { if !(1..=12).contains(&m) { return Err("month 必须在 1..=12".into()) } } else { return Err("yearly 规则必须提供 month".into()) }
        if let Some(d) = input.day_of_month { if !(1..=31).contains(&d) { return Err("day_of_month 必须在 1..=31".into()) } } else { return Err("yearly 规则必须提供 day_of_month".into()) }
    }
    let r = state.db.create_reminder(input.title, input.note, parse_rule(&input.rule), input.time_of_day, input.weekday, input.day_of_month, input.month).await.map_err(|e| e.to_string())?;
    Ok(to_dto(r))
}

#[command]
pub async fn update_reminder(input: UpdateReminderInput, state: State<'_, AppState>) -> Result<ReminderDto, String> {
    if input.rule == "monthly" {
        if let Some(d) = input.day_of_month { if !(1..=31).contains(&d) { return Err("day_of_month 必须在 1..=31".into()) } } else { return Err("monthly 规则必须提供 day_of_month".into()) }
    }
    if input.rule == "yearly" {
        if let Some(m) = input.month { if !(1..=12).contains(&m) { return Err("month 必须在 1..=12".into()) } } else { return Err("yearly 规则必须提供 month".into()) }
        if let Some(d) = input.day_of_month { if !(1..=31).contains(&d) { return Err("day_of_month 必须在 1..=31".into()) } } else { return Err("yearly 规则必须提供 day_of_month".into()) }
    }
    let r = state.db.update_reminder(&input.id, input.title, input.note, parse_rule(&input.rule), input.time_of_day, input.weekday, input.day_of_month, input.month).await.map_err(|e| e.to_string())?;
    Ok(to_dto(r))
}

/// 根据 id 删除提醒。
#[command]
pub async fn remove_reminder(id: String, state: State<'_, AppState>) -> Result<bool, String> {
    state.db.remove_reminder(id).await.map_err(|e| e.to_string())
}

/// 应用版本号。
#[command]
pub fn app_version() -> String { env!("CARGO_PKG_VERSION").to_string() }

#[derive(Debug, Deserialize)]
pub struct SettingsInput { pub dnd_enabled: bool, pub dnd_start: Option<String>, pub dnd_end: Option<String>, pub monthly_edge_strategy: Option<String>, pub yearly_feb29_strategy: Option<String>, pub global_snooze_until: Option<i64> }

#[derive(Debug, Serialize)]
pub struct SettingsDto { pub dnd_enabled: bool, pub dnd_start: Option<String>, pub dnd_end: Option<String>, pub monthly_edge_strategy: Option<String>, pub yearly_feb29_strategy: Option<String>, pub global_snooze_until: Option<i64> }

/// 读取免打扰设置。
#[command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<SettingsDto, String> {
    state.db.get_settings().await.map(|s| SettingsDto{ dnd_enabled: s.dnd_enabled, dnd_start: s.dnd_start, dnd_end: s.dnd_end, monthly_edge_strategy: s.monthly_edge_strategy, yearly_feb29_strategy: s.yearly_feb29_strategy, global_snooze_until: s.global_snooze_until }).map_err(|e| e.to_string())
}

/// 保存免打扰设置，并广播变更事件。
#[command]
pub async fn save_settings(app: tauri::AppHandle, input: SettingsInput, state: State<'_, AppState>) -> Result<(), String> {
    let prev = state.db.get_settings().await.map_err(|e| e.to_string())?;
    let s = Settings { dnd_enabled: input.dnd_enabled, dnd_start: input.dnd_start, dnd_end: input.dnd_end, monthly_edge_strategy: input.monthly_edge_strategy, yearly_feb29_strategy: input.yearly_feb29_strategy, global_snooze_until: input.global_snooze_until };
    state.db.save_settings(s.clone()).await.map_err(|e| e.to_string())?;
    let now_ts = chrono::Local::now().timestamp();
    match (prev.global_snooze_until, s.global_snooze_until) {
        (Some(p), Some(n)) if n > now_ts && n != p => { let mins = ((n - now_ts) / 60).max(1); let _ = state.db.log_action_global_snooze(mins).await; },
        (None, Some(n)) if n > now_ts => { let mins = ((n - now_ts) / 60).max(1); let _ = state.db.log_action_global_snooze(mins).await; },
        (Some(p), None) if p > now_ts => { let _ = state.db.log_action_global_snooze_cancel().await; },
        (Some(p), Some(n)) if p > now_ts && n <= now_ts => { let _ = state.db.log_action_global_snooze_cancel().await; },
        _ => {}
    }
    let _ = app.emit("settings:changed", serde_json::json!({
        "dnd_enabled": s.dnd_enabled,
        "dnd_start": s.dnd_start,
        "dnd_end": s.dnd_end,
        "monthly_edge_strategy": s.monthly_edge_strategy,
        "yearly_feb29_strategy": s.yearly_feb29_strategy,
        "global_snooze_until": s.global_snooze_until
    }));
    Ok(())
}

#[derive(Debug, Serialize)]
pub struct FireLogDto { pub id: i64, pub reminder_id: Option<String>, pub title: String, pub time_of_day: String, pub fired_at: i64, pub action: Option<String>, pub snooze_minutes: Option<i64> }

/// 查询触发历史（限制条数）。
#[command]
pub async fn list_fire_logs(limit: i64, state: State<'_, AppState>) -> Result<Vec<FireLogDto>, String> {
    state.db.list_fire_logs(limit).await.map(|rows| rows.into_iter().map(|(id, rid, title, tod, ts, action, snooze)| FireLogDto{ id, reminder_id: rid, title, time_of_day: tod, fired_at: ts, action, snooze_minutes: snooze }).collect()).map_err(|e| e.to_string())
}

/// 清空触发历史。
#[command]
pub async fn clear_fire_logs(state: State<'_, AppState>) -> Result<(), String> {
    state.db.clear_fire_logs().await.map_err(|e| e.to_string())
}

#[derive(Debug, Serialize)]
pub struct PreviewDto { pub id: String, pub title: String, pub time_of_day: String }

/// 计算并返回“今天剩余时间内”的下一条提醒预览（按本地时间、免打扰不参与计算）。
#[command]
pub async fn next_reminder_preview(state: State<'_, AppState>) -> Result<Option<PreviewDto>, String> {
    let now = Local::now();
    let key = format!("{:02}:{:02}", now.hour(), now.minute());
    let is_workday = matches!(now.weekday().number_from_monday(), 1..=5);
    let settings = state.db.get_settings().await.ok();
    let mes = settings.as_ref().and_then(|s| s.monthly_edge_strategy.clone()).unwrap_or_else(|| "skip".to_string());
    let y29 = settings.as_ref().and_then(|s| s.yearly_feb29_strategy.clone()).unwrap_or_else(|| "skip".to_string());
    if settings.as_ref().and_then(|s| s.global_snooze_until).map_or(false, |until| now.timestamp() < until) { return Ok(None); }
    let items = state.db.list_reminders().await.map_err(|e| e.to_string())?;
    fn parse_hm(s: &str) -> Option<(u32,u32)> {
        let parts: Vec<&str> = s.split(':').collect();
        if parts.len()==2 { if let (Ok(h), Ok(m)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) { Some((h,m)) } else { None } } else { None }
    }
    let cur_hm = parse_hm(&key);
    let mut cands: Vec<Reminder> = Vec::new();
    for r in items {
        if !r.enabled { continue; }
        if let Ok(Some(until)) = state.db.get_snooze_until(&r.id).await { if now.timestamp() < until { continue; } }
        if crate::infra::scheduler::rule_matches_today(now, &r, is_workday, &mes, &y29) {
            if let (Some((ch,cm)), Some((rh,rm))) = (cur_hm, parse_hm(&r.time_of_day)) {
                if (rh,rm) > (ch,cm) { cands.push(r); }
            }
        }
    }
    cands.sort_by_key(|r| {
        let hm = parse_hm(&r.time_of_day).unwrap_or((99,99));
        (hm.0, hm.1)
    });
    if let Some(r) = cands.first() {
        Ok(Some(PreviewDto{ id: r.id.clone(), title: r.title.clone(), time_of_day: r.time_of_day.clone() }))
    } else {
        Ok(None)
    }
}

/// 设置提醒启用/禁用。
#[command]
pub async fn set_reminder_enabled(id: String, enabled: bool, state: State<'_, AppState>) -> Result<(), String> {
    state.db.set_reminder_enabled(&id, enabled).await.map_err(|e| e.to_string())
}

/// 完成提醒（记录完成动作）。
#[command]
pub async fn complete_reminder(id: String, state: State<'_, AppState>) -> Result<(), String> {
    state.db.log_action_complete(&id).await.map_err(|e| e.to_string())
}

/// 延迟提醒 N 分钟（记录延迟动作并用于后续调度抑制）。
#[command]
pub async fn snooze_reminder(id: String, minutes: i64, state: State<'_, AppState>) -> Result<(), String> {
    if !(1..=240).contains(&minutes) { return Err("minutes 需在 1..=240".into()); }
    state.db.log_action_snooze(&id, minutes).await.map_err(|e| e.to_string())
}