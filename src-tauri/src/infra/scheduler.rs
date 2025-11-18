//! 调度器：基于本地时区按分钟轮询触发提醒，并在启动时执行补发逻辑。
//! 时区与 DST：使用 `chrono::Local` 进行本地时间计算，处理模棱两可的本地时间（DST 切换）时以较早时间为准。
use crate::infra::db::Db;
use tauri::{AppHandle, Emitter};
use chrono::{Local, Datelike, Timelike, NaiveTime, NaiveDateTime, LocalResult, TimeZone, NaiveDate, Duration, DateTime};
use tokio::{time::{interval, Duration as StdDuration}};

/// 启动调度器：
/// - 先进行一次“启动补发”（当日已过但未触发的提醒）
/// - 然后每 30s 轮询，当分钟变更时进行触发判定
/// 异常：内部错误不会阻塞应用，仅记录并跳过当前轮次。
pub fn start(app: AppHandle, db: Db) {
    tauri::async_runtime::spawn(async move {
        log::info!(target: "app", "调度器启动：执行一次启动补发并进入轮询");
        {
            let now = Local::now();
            let settings = db.get_settings().await.ok();
            let mes = settings.as_ref().and_then(|s| s.monthly_edge_strategy.clone()).unwrap_or_else(|| "skip".to_string());
            let y29 = settings.as_ref().and_then(|s| s.yearly_feb29_strategy.clone()).unwrap_or_else(|| "skip".to_string());
            let gs_active = settings.as_ref().and_then(|s| s.global_snooze_until).map_or(false, |until| now.timestamp() < until);
            if !gs_active {
                if let Ok(items) = db.list_reminders().await {
                    for r in items {
                        if !r.enabled { continue; }
                        let fire_today = rule_matches_today(now, &r, matches!(now.weekday().number_from_monday(), 1..=5), &mes, &y29);
                        if !fire_today { continue; }
                        if let Ok(Some(until)) = db.get_snooze_until(&r.id).await { if now.timestamp() < until { continue; } }
                        let hm: Option<(u32,u32)> = {
                            let parts: Vec<&str> = r.time_of_day.split(':').collect();
                            if parts.len()==2 { if let (Ok(h), Ok(m)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) { Some((h,m)) } else { None } } else { None }
                        };
                        if let Some((h,m)) = hm {
                            if let Some(t) = NaiveTime::from_hms_opt(h, m, 0) {
                                let ndt = NaiveDateTime::new(now.date_naive(), t);
                                let scheduled_ts = match Local.from_local_datetime(&ndt) { LocalResult::Single(dt) => dt.timestamp(), LocalResult::Ambiguous(dt, _) => dt.timestamp(), _ => ndt.and_utc().timestamp() };
                                if now.timestamp() > scheduled_ts {
                                    if let Ok(fired) = db.has_fired_since(&r.id, scheduled_ts).await { if !fired {
                                        log::info!(target: "app", "启动补发：{} {} {}", r.title, r.time_of_day, match r.rule { crate::domain::Rule::Daily=>"daily", crate::domain::Rule::Workdays=>"workdays", crate::domain::Rule::Weekly=>"weekly", crate::domain::Rule::Monthly=>"monthly", crate::domain::Rule::Yearly=>"yearly" });
                                        let _ = db.log_fire(&r).await;
                                        let _ = app.emit("reminder:fire", serde_json::json!({"id": r.id, "title": r.title, "time_of_day": r.time_of_day, "rule": match r.rule { crate::domain::Rule::Daily=>"daily", crate::domain::Rule::Workdays=>"workdays", crate::domain::Rule::Weekly=>"weekly", crate::domain::Rule::Monthly=>"monthly", crate::domain::Rule::Yearly=>"yearly" }}));
                                    }}
                                }
                            }
                        }
                    }
                }
            }
        }
        let mut ticker = interval(StdDuration::from_secs(30));
        let mut last_key: Option<String> = None;
        loop {
            ticker.tick().await;
            let now = Local::now();
            let key = format!("{:02}:{:02}", now.hour(), now.minute());
            if last_key.as_ref() == Some(&key) { continue; }
            last_key = Some(key.clone());
            let is_workday = matches!(now.weekday().number_from_monday(), 1..=5);
            let settings = db.get_settings().await.ok();
            let mes = settings.as_ref().and_then(|s| s.monthly_edge_strategy.clone()).unwrap_or_else(|| "skip".to_string());
            let y29 = settings.as_ref().and_then(|s| s.yearly_feb29_strategy.clone()).unwrap_or_else(|| "skip".to_string());
            let mut in_dnd = false;
            if let Ok(s) = db.get_settings().await {
                if s.dnd_enabled {
                    let parse = |x: Option<String>| -> Option<(u32,u32)> { x.and_then(|v| {
                        let parts: Vec<&str> = v.split(':').collect();
                        if parts.len()==2 { Some((parts[0].parse().ok()?, parts[1].parse().ok()?)) } else { None }
                    }) };
                    if let (Some((sh,sm)), Some((eh,em))) = (parse(s.dnd_start), parse(s.dnd_end)) {
                        let cur = now.hour()*60 + now.minute();
                        let start = sh*60+sm; let end = eh*60+em;
                        in_dnd = if start <= end { cur>=start && cur<end } else { cur>=start || cur<end };
                    }
                }
            }
            let mut in_global_snooze = false;
            if let Some(s) = &settings { if let Some(until) = s.global_snooze_until { if now.timestamp() < until { in_global_snooze = true; } } }
            if in_dnd || in_global_snooze { continue; }
            if let Ok(items) = db.list_reminders().await {
                for r in items {
                    if !r.enabled { continue; }
                    let fire = rule_matches_today(now, &r, is_workday, &mes, &y29);
                    if fire && r.time_of_day == key {
                        if let Ok(Some(until)) = db.get_snooze_until(&r.id).await { if now.timestamp() < until { continue; } }
                        log::info!(target: "app", "触发提醒：{} {} {}", r.title, r.time_of_day, match r.rule { crate::domain::Rule::Daily=>"daily", crate::domain::Rule::Workdays=>"workdays", crate::domain::Rule::Weekly=>"weekly", crate::domain::Rule::Monthly=>"monthly", crate::domain::Rule::Yearly=>"yearly" });
                        let _ = db.log_fire(&r).await;
                        let _ = app.emit("reminder:fire", serde_json::json!({"id": r.id, "title": r.title, "time_of_day": r.time_of_day, "rule": match r.rule { crate::domain::Rule::Daily=>"daily", crate::domain::Rule::Workdays=>"workdays", crate::domain::Rule::Weekly=>"weekly", crate::domain::Rule::Monthly=>"monthly", crate::domain::Rule::Yearly=>"yearly" }}));
                    }
                }
            }
        }
    });
}

/// 计算某年某月的天数（本地历法）。
pub(crate) fn days_in_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    let first_next = NaiveDate::from_ymd_opt(ny, nm, 1).unwrap();
    let last = first_next - Duration::days(1);
    last.day()
}

/// 规则判定：是否在传入日期当日触发（不含具体分钟比对）。
pub(crate) fn rule_matches_today(now: DateTime<Local>, r: &crate::domain::Reminder, is_workday: bool, mes: &str, y29: &str) -> bool {
    match r.rule {
        crate::domain::Rule::Daily => true,
        crate::domain::Rule::Workdays => is_workday,
        crate::domain::Rule::Weekly => {
            if let Some(wd) = r.weekday { wd as u32 == now.weekday().number_from_monday() } else { false }
        },
        crate::domain::Rule::Monthly => {
            if let Some(d) = r.day_of_month {
                let dim = days_in_month(now.year(), now.month());
                if d as u32 <= dim { (now.day() as u32) == d as u32 } else { mes == "rollover_end" && (now.day() as u32) == dim }
            } else { false }
        },
        crate::domain::Rule::Yearly => {
            if let (Some(m), Some(d)) = (r.month, r.day_of_month) {
                let mm_ok = (now.month() as u8) == m;
                if !mm_ok { false } else {
                    let dim = days_in_month(now.year(), now.month());
                    if d as u32 <= dim { (now.day() as u32) == d as u32 } else if m == 2 && d == 29 { y29 == "rollover_feb28" && now.day() == 28 } else { false }
                }
            } else { false }
        },
    }
}

pub(crate) fn scheduled_ts_today(now: DateTime<Local>, time_of_day: &str) -> Option<i64> {
    let parts: Vec<&str> = time_of_day.split(':').collect();
    if parts.len()==2 {
        if let (Ok(h), Ok(m)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) {
            if let Some(t) = NaiveTime::from_hms_opt(h, m, 0) {
                let ndt = NaiveDateTime::new(now.date_naive(), t);
                let ts = match Local.from_local_datetime(&ndt) { LocalResult::Single(dt) => dt.timestamp(), LocalResult::Ambiguous(dt, _) => dt.timestamp(), _ => ndt.and_utc().timestamp() };
                return Some(ts);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{days_in_month, rule_matches_today, scheduled_ts_today};
    use chrono::{Local, TimeZone};
    use crate::domain::{Reminder, Rule};

    #[test]
    fn test_days_in_month_basic() {
        assert_eq!(days_in_month(2025, 1), 31);
        assert_eq!(days_in_month(2025, 4), 30);
        assert_eq!(days_in_month(2025, 2), 28);
        assert_eq!(days_in_month(2024, 2), 29);
    }

    #[test]
    fn test_rule_matches_monthly_rollover_end() {
        // 2025-04-30 12:00，本月天数30；设置 day_of_month=31，策略 rollover_end
        let dt = Local.with_ymd_and_hms(2025, 4, 30, 12, 0, 0).unwrap();
        let r = Reminder{ id: "x".into(), title: "t".into(), note: None, rule: Rule::Monthly, time_of_day: "12:00".into(), weekday: None, day_of_month: Some(31), month: None, enabled: true };
        assert!(rule_matches_today(dt, &r, true, "rollover_end", "skip"));
        assert!(!rule_matches_today(dt, &r, true, "skip", "skip"));
    }

    #[test]
    fn test_rule_matches_yearly_feb29_rollover() {
        // 非闰年的 2-28、2-29 测试
        let dt228 = Local.with_ymd_and_hms(2025, 2, 28, 9, 0, 0).unwrap();
        let dt229 = Local.with_ymd_and_hms(2025, 2, 29, 9, 0, 0);
        let r = Reminder{ id: "y".into(), title: "t".into(), note: None, rule: Rule::Yearly, time_of_day: "09:00".into(), weekday: None, day_of_month: Some(29), month: Some(2), enabled: true };
        assert!(rule_matches_today(dt228, &r, true, "skip", "rollover_feb28"));
        assert!(!rule_matches_today(dt228, &r, true, "skip", "skip"));
        assert!(matches!(dt229, chrono::LocalResult::None));
    }

    #[test]
    fn test_rule_matches_monthly_skip() {
        let dt = Local.with_ymd_and_hms(2025, 4, 30, 12, 0, 0).unwrap();
        let r = Reminder{ id: "x".into(), title: "t".into(), note: None, rule: Rule::Monthly, time_of_day: "12:00".into(), weekday: None, day_of_month: Some(31), month: None, enabled: true };
        assert!(!rule_matches_today(dt, &r, true, "skip", "skip"));
    }

    #[test]
    fn test_rule_matches_weekly_match() {
        let dt = Local.with_ymd_and_hms(2025, 11, 17, 9, 0, 0).unwrap();
        // 2025-11-17 是周一（1）
        let r = Reminder{ id: "w".into(), title: "t".into(), note: None, rule: Rule::Weekly, time_of_day: "09:00".into(), weekday: Some(1), day_of_month: None, month: None, enabled: true };
        assert!(rule_matches_today(dt, &r, true, "skip", "skip"));
    }

    #[test]
    fn test_rule_matches_yearly_feb29_skip() {
        let dt228 = Local.with_ymd_and_hms(2025, 2, 28, 9, 0, 0).unwrap();
        let r = Reminder{ id: "y2".into(), title: "t".into(), note: None, rule: Rule::Yearly, time_of_day: "09:00".into(), weekday: None, day_of_month: Some(29), month: Some(2), enabled: true };
        assert!(!rule_matches_today(dt228, &r, true, "skip", "skip"));
    }

    #[test]
    fn test_startup_catchup_monthly_rollover_end() {
        let now = Local.with_ymd_and_hms(2025, 4, 30, 12, 10, 0).unwrap();
        let r = Reminder{ id: "x".into(), title: "t".into(), note: None, rule: Rule::Monthly, time_of_day: "12:00".into(), weekday: None, day_of_month: Some(31), month: None, enabled: true };
        let fire_today = rule_matches_today(now, &r, true, "rollover_end", "skip");
        let ts = scheduled_ts_today(now, &r.time_of_day).unwrap();
        assert!(fire_today && now.timestamp() > ts);
    }

    #[test]
    fn test_startup_catchup_yearly_feb29_rollover() {
        let now = Local.with_ymd_and_hms(2025, 2, 28, 10, 10, 0).unwrap();
        let r = Reminder{ id: "y3".into(), title: "t".into(), note: None, rule: Rule::Yearly, time_of_day: "10:00".into(), weekday: None, day_of_month: Some(29), month: Some(2), enabled: true };
        let fire_today = rule_matches_today(now, &r, true, "skip", "rollover_feb28");
        let ts = scheduled_ts_today(now, &r.time_of_day).unwrap();
        assert!(fire_today && now.timestamp() > ts);
    }

    #[test]
    fn test_no_startup_catchup_future_time() {
        let now = Local.with_ymd_and_hms(2025, 11, 17, 8, 0, 0).unwrap();
        let r = Reminder{ id: "f".into(), title: "t".into(), note: None, rule: Rule::Daily, time_of_day: "09:00".into(), weekday: None, day_of_month: None, month: None, enabled: true };
        let fire_today = rule_matches_today(now, &r, true, "skip", "skip");
        let ts = scheduled_ts_today(now, &r.time_of_day).unwrap();
        assert!(fire_today && now.timestamp() < ts);
    }
}