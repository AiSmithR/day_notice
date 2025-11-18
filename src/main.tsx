import React from 'react'
import ReactDOM from 'react-dom/client'
import App from './App'
import 'antd/dist/reset.css'
import { listen } from '@tauri-apps/api/event'
import { sendNotify } from './services/notifications'
import { getSettings, saveSettings } from './services/settings'
import { TrayIcon } from '@tauri-apps/api/tray'
import { Menu } from '@tauri-apps/api/menu'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { exit } from '@tauri-apps/plugin-process'
import { defaultWindowIcon } from '@tauri-apps/api/app'
import { invoke } from '@tauri-apps/api/core'

const isTauri = typeof window !== 'undefined' && !!(window as any).__TAURI__

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
)
if (isTauri) {
  ;(async () => { try { const w = await getCurrentWindow(); await w.show(); await w.setFocus(); } catch {} })()
  setTimeout(async () => { try { const w = await getCurrentWindow(); await w.show(); await w.setFocus(); } catch {} }, 1500)
}

/** 触发事件载荷模型 */
type ReminderFirePayload = { id: string; title: string; time_of_day: string; rule: 'daily' | 'workdays' | 'weekly' | 'monthly' | 'yearly' }
if (isTauri) {
  listen('reminder:fire', async (e) => {
    const p = e.payload as unknown as ReminderFirePayload
    sendNotify({ title: p.title, body: p.time_of_day })
  })
}

let tray: TrayIcon | null = null

async function buildTrayMenu(): Promise<Menu> {
  const preview = await invoke<{ id: string; title: string; time_of_day: string } | null>('next_reminder_preview').catch(() => null)
  const s = await getSettings()
  const nowSec = Math.floor(Date.now() / 1000)
  const globText = s.global_snooze_until && s.global_snooze_until > nowSec ? `全局暂停至 ${new Date(s.global_snooze_until * 1000).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}` : '全局暂停：未开启'
  const statusText = `免打扰：${s.dnd_enabled ? '已开启' : '已关闭'} | ${globText}`
  const previewText = preview ? `下一提醒：${preview.title} ${preview.time_of_day}` : '下一提醒：今日无'
  return await Menu.new({
    items: [
      { id: 'preview', text: previewText },
      { id: 'status', text: statusText },
      { id: 'open', text: '打开主界面', action: async () => { const w = await getCurrentWindow(); await w.show(); await w.setFocus() } },
      { id: 'dnd-on', text: '开启免打扰', action: async () => { const s2 = await getSettings(); await saveSettings({ dnd_enabled: true, dnd_start: s2.dnd_start, dnd_end: s2.dnd_end, monthly_edge_strategy: s2.monthly_edge_strategy, yearly_feb29_strategy: s2.yearly_feb29_strategy, global_snooze_until: s2.global_snooze_until }) } },
      { id: 'dnd-off', text: '关闭免打扰', action: async () => { const s3 = await getSettings(); await saveSettings({ dnd_enabled: false, dnd_start: s3.dnd_start, dnd_end: s3.dnd_end, monthly_edge_strategy: s3.monthly_edge_strategy, yearly_feb29_strategy: s3.yearly_feb29_strategy, global_snooze_until: s3.global_snooze_until }) } },
      { id: 'global-snooze-30', text: '全局暂停30分钟', action: async () => { const s4 = await getSettings(); const until = Math.floor(Date.now()/1000) + 30*60; await saveSettings({ dnd_enabled: s4.dnd_enabled, dnd_start: s4.dnd_start, dnd_end: s4.dnd_end, monthly_edge_strategy: s4.monthly_edge_strategy, yearly_feb29_strategy: s4.yearly_feb29_strategy, global_snooze_until: until }); await sendNotify({ title: '已全局暂停 30 分钟' }) } },
      { id: 'global-snooze-60', text: '全局暂停1小时', action: async () => { const s5 = await getSettings(); const until = Math.floor(Date.now()/1000) + 60*60; await saveSettings({ dnd_enabled: s5.dnd_enabled, dnd_start: s5.dnd_start, dnd_end: s5.dnd_end, monthly_edge_strategy: s5.monthly_edge_strategy, yearly_feb29_strategy: s5.yearly_feb29_strategy, global_snooze_until: until }); await sendNotify({ title: '已全局暂停 1 小时' }) } },
      { id: 'global-snooze-cancel', text: '取消全局暂停', action: async () => { const s6 = await getSettings(); await saveSettings({ dnd_enabled: s6.dnd_enabled, dnd_start: s6.dnd_start, dnd_end: s6.dnd_end, monthly_edge_strategy: s6.monthly_edge_strategy, yearly_feb29_strategy: s6.yearly_feb29_strategy, global_snooze_until: undefined }); await sendNotify({ title: '已取消全局暂停' }) } },
      { id: 'snooze5', text: '暂停提醒5分钟', action: async () => { const p = await invoke<{ id: string; title: string; time_of_day: string }|null>('next_reminder_preview').catch(()=>null); if (p) { await invoke('snooze_reminder', { id: p.id, minutes: 5 }); await sendNotify({ title: '已延迟 5 分钟', body: p.title }) } } },
      { id: 'snooze10', text: '暂停提醒10分钟', action: async () => { const p = await invoke<{ id: string; title: string; time_of_day: string }|null>('next_reminder_preview').catch(()=>null); if (p) { await invoke('snooze_reminder', { id: p.id, minutes: 10 }); await sendNotify({ title: '已延迟 10 分钟', body: p.title }) } } },
      { id: 'snooze30', text: '暂停提醒30分钟', action: async () => { const p = await invoke<{ id: string; title: string; time_of_day: string }|null>('next_reminder_preview').catch(()=>null); if (p) { await invoke('snooze_reminder', { id: p.id, minutes: 30 }); await sendNotify({ title: '已延迟 30 分钟', body: p.title }) } } },
      { id: 'quit', text: '退出', action: async () => { await exit(0) } }
    ]
  })
}

async function initTray() {
  const icon = (await defaultWindowIcon()) ?? undefined
  tray = await TrayIcon.new({
    menu: await buildTrayMenu(),
    menuOnLeftClick: true,
    icon,
    tooltip: '每日提醒',
    action: async (evt) => {
      if (evt.type === 'DoubleClick') {
        const w = await getCurrentWindow();
        await w.show();
        await w.setFocus();
      }
    }
  })
  setInterval(async () => { if (tray) tray.setMenu(await buildTrayMenu()) }, 60_000)
  listen('settings:changed', async () => { if (tray) tray.setMenu(await buildTrayMenu()) })
  listen('reminder:fire', async () => { if (tray) tray.setMenu(await buildTrayMenu()) })
}

if (isTauri) { initTray() }