-- 初始化表结构：reminders / fire_logs / settings
CREATE TABLE IF NOT EXISTS reminders (
  id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  note TEXT,
  rule TEXT NOT NULL,
  time_of_day TEXT NOT NULL,
  weekday INTEGER,
  created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS fire_logs (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  reminder_id TEXT,
  title TEXT NOT NULL,
  time_of_day TEXT NOT NULL,
  rule TEXT NOT NULL,
  fired_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS ix_fire_logs_rid_fired ON fire_logs(reminder_id, fired_at);

CREATE TABLE IF NOT EXISTS settings (
  id INTEGER PRIMARY KEY CHECK (id=1),
  dnd_enabled INTEGER NOT NULL DEFAULT 0,
  dnd_start TEXT,
  dnd_end TEXT
);

INSERT OR IGNORE INTO settings (id, dnd_enabled, dnd_start, dnd_end) VALUES (1, 0, '22:00', '07:00');