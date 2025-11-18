/** 历史服务：触发日志的查询与清理。*/
import { invoke } from '@tauri-apps/api/core'

/** 历史项模型 */
export interface FireLogItem { id: number; reminder_id?: string; title: string; time_of_day: string; fired_at: number; action?: string; snooze_minutes?: number }

/** 查询触发历史 */
export async function listFireLogs(limit = 100): Promise<FireLogItem[]> {
  return await invoke<FireLogItem[]>('list_fire_logs', { limit })
}

/** 清空触发历史 */
export async function clearFireLogs(): Promise<void> {
  await invoke<void>('clear_fire_logs')
}