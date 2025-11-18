-- 增加 reminders 启用开关字段，默认启用
ALTER TABLE reminders ADD COLUMN enabled INTEGER DEFAULT 1;
UPDATE reminders SET enabled = COALESCE(enabled, 1);