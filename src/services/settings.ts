/** 设置服务：读取与保存免打扰设置（HH:mm）。*/
import { invoke } from '@tauri-apps/api/core'

/** 应用设置模型 */
export interface AppSettings {
  dnd_enabled: boolean
  dnd_start?: string
  dnd_end?: string
  monthly_edge_strategy?: 'skip' | 'rollover_end'
  yearly_feb29_strategy?: 'skip' | 'rollover_feb28'
  global_snooze_until?: number
}

/** 读取设置 */
export async function getSettings(): Promise<AppSettings> {
  return await invoke<AppSettings>('get_settings')
}

/** 保存设置 */
export async function saveSettings(s: AppSettings): Promise<void> {
  await invoke<void>('save_settings', { input: s })
}