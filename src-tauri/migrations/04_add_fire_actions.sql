-- fire_logs 增加动作与暂停分钟字段（用于完成/延迟）
ALTER TABLE fire_logs ADD COLUMN action TEXT;
ALTER TABLE fire_logs ADD COLUMN snooze_minutes INTEGER;