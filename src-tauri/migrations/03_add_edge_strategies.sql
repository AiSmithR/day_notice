-- 设置表增加边界策略，默认 skip
ALTER TABLE settings ADD COLUMN monthly_edge_strategy TEXT DEFAULT 'skip';
ALTER TABLE settings ADD COLUMN yearly_feb29_strategy TEXT DEFAULT 'skip';
UPDATE settings SET monthly_edge_strategy = COALESCE(monthly_edge_strategy, 'skip');
UPDATE settings SET yearly_feb29_strategy = COALESCE(yearly_feb29_strategy, 'skip');