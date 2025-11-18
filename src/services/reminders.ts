/** 提醒服务：封装与后端命令的交互。异常会在调用处处理。*/
import { invoke } from '@tauri-apps/api/core'
import type { ReminderItem } from '../types/reminder'

/** 列出所有提醒 */
export async function listReminders(): Promise<ReminderItem[]> {
  const res = await invoke<{
    id: string; title: string; note?: string; rule: string; time_of_day: string; weekday?: number; day_of_month?: number; month?: number; enabled?: boolean
  }[]>("list_reminders")
  return res.map(r => ({ id: r.id, title: r.title, note: r.note, rule: r.rule as any, timeOfDay: r.time_of_day, weekday: r.weekday, dayOfMonth: r.day_of_month, month: r.month, enabled: r.enabled }))
}

/** 创建提醒（时间使用 HH:mm 字符串） */
export async function createReminder(input: Omit<ReminderItem, 'id' | 'timeOfDay'> & { timeOfDay: string }): Promise<ReminderItem> {
  const payload = { title: input.title, note: input.note, rule: input.rule, time_of_day: input.timeOfDay, weekday: input.weekday, day_of_month: input.dayOfMonth, month: input.month }
  const r = await invoke<{ id: string; title: string; note?: string; rule: string; time_of_day: string; weekday?: number; day_of_month?: number; month?: number; enabled?: boolean }>("create_reminder", { input: payload })
  return { id: r.id, title: r.title, note: r.note, rule: r.rule as any, timeOfDay: r.time_of_day, weekday: r.weekday, dayOfMonth: r.day_of_month, month: r.month, enabled: r.enabled }
}

export async function updateReminder(input: Omit<ReminderItem, 'timeOfDay'> & { timeOfDay: string }): Promise<ReminderItem> {
  const payload = { id: input.id, title: input.title, note: input.note, rule: input.rule, time_of_day: input.timeOfDay, weekday: input.weekday, day_of_month: input.dayOfMonth, month: input.month }
  const r = await invoke<{ id: string; title: string; note?: string; rule: string; time_of_day: string; weekday?: number; day_of_month?: number; month?: number; enabled?: boolean }>("update_reminder", { input: payload })
  return { id: r.id, title: r.title, note: r.note, rule: r.rule as any, timeOfDay: r.time_of_day, weekday: r.weekday, dayOfMonth: r.day_of_month, month: r.month, enabled: r.enabled }
}

/** 删除提醒 */
export async function removeReminder(id: string): Promise<void> {
  await invoke<boolean>("remove_reminder", { id })
}

/** 设置启用/禁用 */
export async function setReminderEnabled(id: string, enabled: boolean): Promise<void> {
  await invoke<void>('set_reminder_enabled', { id, enabled })
}