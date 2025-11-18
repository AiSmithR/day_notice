-- 增加每月/每年规则字段
ALTER TABLE reminders ADD COLUMN day_of_month INTEGER;
ALTER TABLE reminders ADD COLUMN month INTEGER;