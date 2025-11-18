//! 数据访问层：负责 SQLite 连接与表结构初始化，以及面向业务的查询与写入。
//! 前置条件：只在应用本地数据目录下创建数据库文件；禁止写入敏感信息。
//! 异常：数据库不可用时上抛 `sqlx::Error` 并在入口处提示。
use sqlx::{Pool, Sqlite, sqlite::{SqlitePoolOptions, SqliteConnectOptions}, Row};
use std::path::Path;
use crate::domain::{Reminder, Rule, Settings};

#[derive(Clone)]
/// SQLite 连接池封装。
pub struct Db(pub Pool<Sqlite>);

impl Db {
    /// 通过连接字符串连接数据库（主要用于测试）。
    pub async fn connect(path: &str) -> Result<Self, sqlx::Error> {
        let pool = SqlitePoolOptions::new().connect(path).await?;
        let db = Self(pool);
        db.init().await?;
        Ok(db)
    }

    /// 通过文件路径连接 SQLite；不存在时自动创建。
    /// 复杂度：O(1)。
    pub async fn connect_file(path: &Path) -> Result<Self, sqlx::Error> {
        let opts = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true);
        let pool = SqlitePoolOptions::new().connect_with(opts).await?;
        let db = Self(pool);
        db.init().await?;
        Ok(db)
    }

    async fn init(&self) -> Result<(), sqlx::Error> {
        sqlx::migrate!("./migrations").run(&self.0).await?;
        Ok(())
    }

    /// 查询所有提醒，返回业务模型列表。
    pub async fn list_reminders(&self) -> Result<Vec<Reminder>, sqlx::Error> {
        let rows = sqlx::query("SELECT id, title, note, rule, time_of_day, weekday, day_of_month, month, enabled FROM reminders")
            .fetch_all(&self.0)
            .await?;
        let mut items = Vec::with_capacity(rows.len());
        for r in rows {
            let rule_s: String = r.get("rule");
            let rule = match rule_s.as_str() {"daily"=>Rule::Daily, "workdays"=>Rule::Workdays, "weekly"=>Rule::Weekly, "monthly"=>Rule::Monthly, "yearly"=>Rule::Yearly, _=>Rule::Daily};
            let note: Option<String> = r.try_get("note").ok();
            let id: String = r.get("id");
            let title: String = r.get("title");
            let time_of_day: String = r.get("time_of_day");
            let weekday: Option<i64> = r.try_get("weekday").ok();
            let day_of_month: Option<i64> = r.try_get("day_of_month").ok();
            let month: Option<i64> = r.try_get("month").ok();
            let weekday_u8 = weekday.map(|v| v as u8);
            let dom_u8 = day_of_month.map(|v| v as u8);
            let month_u8 = month.map(|v| v as u8);
            let enabled_i: Option<i64> = r.try_get("enabled").ok();
            let enabled = enabled_i.map(|v| v != 0).unwrap_or(true);
            items.push(Reminder{ id, title, note, rule, time_of_day, weekday: weekday_u8, day_of_month: dom_u8, month: month_u8, enabled });
        }
        Ok(items)
    }

    /// 创建提醒并返回创建后的实体。
    pub async fn create_reminder(&self, title: String, note: Option<String>, rule: Rule, time_of_day: String, weekday: Option<u8>, day_of_month: Option<u8>, month: Option<u8>) -> Result<Reminder, sqlx::Error> {
        let id = nanoid::nanoid!(10);
        let rule_str = match rule { Rule::Daily=>"daily", Rule::Workdays=>"workdays", Rule::Weekly=>"weekly", Rule::Monthly=>"monthly", Rule::Yearly=>"yearly" };
        sqlx::query("INSERT INTO reminders (id, title, note, rule, time_of_day, weekday, day_of_month, month, enabled, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 1, strftime('%s','now'))")
            .bind(&id)
            .bind(&title)
            .bind(&note)
            .bind(&rule_str)
            .bind(&time_of_day)
            .bind(weekday.map(|v| v as i64))
            .bind(day_of_month.map(|v| v as i64))
            .bind(month.map(|v| v as i64))
            .execute(&self.0)
            .await?;
        Ok(Reminder{ id, title, note, rule, time_of_day, weekday, day_of_month, month, enabled: true })
    }

    pub async fn update_reminder(&self, id: &str, title: String, note: Option<String>, rule: Rule, time_of_day: String, weekday: Option<u8>, day_of_month: Option<u8>, month: Option<u8>) -> Result<Reminder, sqlx::Error> {
        let rule_str = match rule { Rule::Daily=>"daily", Rule::Workdays=>"workdays", Rule::Weekly=>"weekly", Rule::Monthly=>"monthly", Rule::Yearly=>"yearly" };
        sqlx::query("UPDATE reminders SET title = ?, note = ?, rule = ?, time_of_day = ?, weekday = ?, day_of_month = ?, month = ? WHERE id = ?")
            .bind(&title)
            .bind(&note)
            .bind(&rule_str)
            .bind(&time_of_day)
            .bind(weekday.map(|v| v as i64))
            .bind(day_of_month.map(|v| v as i64))
            .bind(month.map(|v| v as i64))
            .bind(id)
            .execute(&self.0)
            .await?;
        Ok(Reminder{ id: id.to_string(), title, note, rule, time_of_day, weekday, day_of_month, month, enabled: self.get_reminder(id).await?.map(|r| r.enabled).unwrap_or(true) })
    }

    /// 根据 id 删除提醒，返回是否删除了记录。
    pub async fn remove_reminder(&self, id: String) -> Result<bool, sqlx::Error> {
        let res = sqlx::query("DELETE FROM reminders WHERE id = ?")
            .bind(&id)
            .execute(&self.0)
            .await?;
        Ok(res.rows_affected() > 0)
    }

    /// 写入触发历史，用于审计与统计。
    pub async fn log_fire(&self, r: &Reminder) -> Result<(), sqlx::Error> {
        let rule_str = match r.rule { Rule::Daily=>"daily", Rule::Workdays=>"workdays", Rule::Weekly=>"weekly", Rule::Monthly=>"monthly", Rule::Yearly=>"yearly" };
        sqlx::query("INSERT INTO fire_logs (reminder_id, title, time_of_day, rule, fired_at) VALUES (?, ?, ?, ?, strftime('%s','now'))")
            .bind(&r.id)
            .bind(&r.title)
            .bind(&r.time_of_day)
            .bind(rule_str)
            .execute(&self.0)
            .await?;
        Ok(())
    }

    /// 查询触发历史（按时间倒序，限制条数）。
    pub async fn list_fire_logs(&self, limit: i64) -> Result<Vec<(i64, Option<String>, String, String, i64, Option<String>, Option<i64>)>, sqlx::Error> {
        let rows = sqlx::query("SELECT id, reminder_id, title, time_of_day, fired_at, action, snooze_minutes FROM fire_logs ORDER BY fired_at DESC LIMIT ?")
            .bind(limit)
            .fetch_all(&self.0)
            .await?;
        let mut items = Vec::with_capacity(rows.len());
        for r in rows {
            let id: i64 = r.get("id");
            let reminder_id: Option<String> = r.try_get("reminder_id").ok();
            let title: String = r.get("title");
            let time_of_day: String = r.get("time_of_day");
            let fired_at: i64 = r.get("fired_at");
            let action: Option<String> = r.try_get("action").ok();
            let snooze_minutes: Option<i64> = r.try_get("snooze_minutes").ok();
            items.push((id, reminder_id, title, time_of_day, fired_at, action, snooze_minutes));
        }
        Ok(items)
    }

    /// 清空触发历史。
    pub async fn clear_fire_logs(&self) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM fire_logs").execute(&self.0).await?;
        Ok(())
    }

    /// 判断某提醒在给定时间点之后是否已触发，用于启动补发的去重。
    pub async fn has_fired_since(&self, rid: &str, since: i64) -> Result<bool, sqlx::Error> {
        let cnt: (i64,) = sqlx::query_as("SELECT COUNT(1) FROM fire_logs WHERE reminder_id = ? AND fired_at >= ?")
            .bind(rid)
            .bind(since)
            .fetch_one(&self.0)
            .await?;
        Ok(cnt.0 > 0)
    }

    /// 根据 id 读取提醒对象。
    pub async fn get_reminder(&self, id: &str) -> Result<Option<Reminder>, sqlx::Error> {
        if let Some(r) = sqlx::query("SELECT id, title, note, rule, time_of_day, weekday, day_of_month, month, enabled FROM reminders WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.0)
            .await? {
            let rule_s: String = r.get("rule");
            let rule = match rule_s.as_str() {"daily"=>Rule::Daily, "workdays"=>Rule::Workdays, "weekly"=>Rule::Weekly, "monthly"=>Rule::Monthly, "yearly"=>Rule::Yearly, _=>Rule::Daily};
            let note: Option<String> = r.try_get("note").ok();
            let id: String = r.get("id");
            let title: String = r.get("title");
            let time_of_day: String = r.get("time_of_day");
            let weekday: Option<i64> = r.try_get("weekday").ok();
            let day_of_month: Option<i64> = r.try_get("day_of_month").ok();
            let month: Option<i64> = r.try_get("month").ok();
            let weekday_u8 = weekday.map(|v| v as u8);
            let dom_u8 = day_of_month.map(|v| v as u8);
            let month_u8 = month.map(|v| v as u8);
            let enabled_i: Option<i64> = r.try_get("enabled").ok();
            let enabled = enabled_i.map(|v| v != 0).unwrap_or(true);
            Ok(Some(Reminder{ id, title, note, rule, time_of_day, weekday: weekday_u8, day_of_month: dom_u8, month: month_u8, enabled }))
        } else {
            Ok(None)
        }
    }

    /// 设置提醒启用/禁用。
    pub async fn set_reminder_enabled(&self, id: &str, enabled: bool) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE reminders SET enabled = ? WHERE id = ?")
            .bind(if enabled { 1 } else { 0 })
            .bind(id)
            .execute(&self.0)
            .await?;
        Ok(())
    }

    /// 记录“完成”动作到 fire_logs。
    pub async fn log_action_complete(&self, rid: &str) -> Result<(), sqlx::Error> {
        let r = self.get_reminder(rid).await?.ok_or(sqlx::Error::RowNotFound)?;
        let rule_str = match r.rule { Rule::Daily=>"daily", Rule::Workdays=>"workdays", Rule::Weekly=>"weekly", Rule::Monthly=>"monthly", Rule::Yearly=>"yearly" };
        sqlx::query("INSERT INTO fire_logs (reminder_id, title, time_of_day, rule, fired_at, action) VALUES (?, ?, ?, ?, strftime('%s','now'), 'completed')")
            .bind(&r.id)
            .bind(&r.title)
            .bind(&r.time_of_day)
            .bind(rule_str)
            .execute(&self.0)
            .await?;
        Ok(())
    }

    /// 记录“延迟 N 分钟”动作到 fire_logs。
    pub async fn log_action_snooze(&self, rid: &str, minutes: i64) -> Result<(), sqlx::Error> {
        let r = self.get_reminder(rid).await?.ok_or(sqlx::Error::RowNotFound)?;
        let rule_str = match r.rule { Rule::Daily=>"daily", Rule::Workdays=>"workdays", Rule::Weekly=>"weekly", Rule::Monthly=>"monthly", Rule::Yearly=>"yearly" };
        sqlx::query("INSERT INTO fire_logs (reminder_id, title, time_of_day, rule, fired_at, action, snooze_minutes) VALUES (?, ?, ?, ?, strftime('%s','now'), 'snooze', ?)" )
            .bind(&r.id)
            .bind(&r.title)
            .bind(&r.time_of_day)
            .bind(rule_str)
            .bind(minutes)
            .execute(&self.0)
            .await?;
        Ok(())
    }

    pub async fn log_action_global_snooze(&self, minutes: i64) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO fire_logs (reminder_id, title, time_of_day, rule, fired_at, action, snooze_minutes) VALUES (NULL, '全局暂停', '', 'global', strftime('%s','now'), 'global_snooze', ?)" )
            .bind(minutes)
            .execute(&self.0)
            .await?;
        Ok(())
    }

    pub async fn log_action_global_snooze_cancel(&self) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO fire_logs (reminder_id, title, time_of_day, rule, fired_at, action) VALUES (NULL, '取消全局暂停', '', 'global', strftime('%s','now'), 'global_snooze_cancel')" )
            .execute(&self.0)
            .await?;
        Ok(())
    }

    /// 读取该提醒当前是否存在“暂停至某时刻”的抑制时间。
    pub async fn get_snooze_until(&self, rid: &str) -> Result<Option<i64>, sqlx::Error> {
        if let Some(row) = sqlx::query("SELECT snooze_minutes, fired_at FROM fire_logs WHERE reminder_id = ? AND action = 'snooze' ORDER BY fired_at DESC LIMIT 1")
            .bind(rid)
            .fetch_optional(&self.0)
            .await? {
            let mins: Option<i64> = row.try_get("snooze_minutes").ok();
            let fired_at: i64 = row.get("fired_at");
            if let Some(m) = mins { return Ok(Some(fired_at + m * 60)); }
        }
        Ok(None)
    }

    /// 读取免打扰与边界策略设置。
    pub async fn get_settings(&self) -> Result<Settings, sqlx::Error> {
        let row = sqlx::query("SELECT dnd_enabled, dnd_start, dnd_end, monthly_edge_strategy, yearly_feb29_strategy, global_snooze_until FROM settings WHERE id=1")
            .fetch_one(&self.0)
            .await?;
        let enabled_i: i64 = row.get("dnd_enabled");
        let start: Option<String> = row.try_get("dnd_start").ok();
        let end: Option<String> = row.try_get("dnd_end").ok();
        let mes: Option<String> = row.try_get("monthly_edge_strategy").ok();
        let y29: Option<String> = row.try_get("yearly_feb29_strategy").ok();
        let gs: Option<i64> = row.try_get("global_snooze_until").ok();
        Ok(Settings { dnd_enabled: enabled_i != 0, dnd_start: start, dnd_end: end, monthly_edge_strategy: mes, yearly_feb29_strategy: y29, global_snooze_until: gs })
    }

    /// 保存免打扰与边界策略设置。
    pub async fn save_settings(&self, s: Settings) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE settings SET dnd_enabled = ?, dnd_start = ?, dnd_end = ?, monthly_edge_strategy = ?, yearly_feb29_strategy = ?, global_snooze_until = ? WHERE id=1")
            .bind(if s.dnd_enabled { 1 } else { 0 })
            .bind(&s.dnd_start)
            .bind(&s.dnd_end)
            .bind(&s.monthly_edge_strategy)
            .bind(&s.yearly_feb29_strategy)
            .bind(&s.global_snooze_until)
            .execute(&self.0)
            .await?;
        Ok(())
    }
}