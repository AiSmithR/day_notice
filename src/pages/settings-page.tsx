import React, { useState } from 'react'
import { Card, Form, Switch, Space, TimePicker, Button, Select, App as AntdApp } from 'antd'
import { listen } from '@tauri-apps/api/event'
import dayjs from 'dayjs'
import { enable as enableAutostart, disable as disableAutostart, isEnabled as isAutostartEnabled } from '@tauri-apps/plugin-autostart'
import { getSettings, saveSettings } from '../services/settings'

interface SettingsValues { autostart?: boolean; dndEnabled?: boolean; dndStart?: dayjs.Dayjs; dndEnd?: dayjs.Dayjs; monthlyEdgeStrategy?: 'skip' | 'rollover_end'; yearlyFeb29Strategy?: 'skip' | 'rollover_feb28'; darkMode?: boolean }

/** 设置页：管理开机自启与免打扰时段。*/
export default function SettingsPage(props: { onThemeChange?: (mode: 'light' | 'dark') => void }) {
  const { message } = AntdApp.useApp()
  const isTauriEnv = () => {
    if (typeof window === 'undefined') return false
    const w: any = window as any
    return !!w.__TAURI__ || !!w.__TAURI_INTERNALS__
  }
  const [form] = Form.useForm<SettingsValues>()
  const [saving, setSaving] = useState(false)
  const [globalUntil, setGlobalUntil] = useState<number | undefined>(undefined)
  const [nowSec, setNowSec] = useState(Math.floor(Date.now() / 1000))
  React.useEffect(() => {
    (async () => {
      if (isTauriEnv()) {
        const enabled = await isAutostartEnabled()
        const s = await getSettings()
        form.setFieldsValue({
          autostart: enabled,
          dndEnabled: s.dnd_enabled,
          dndStart: dayjs(s.dnd_start || '22:00', 'HH:mm'),
          dndEnd: dayjs(s.dnd_end || '07:00', 'HH:mm'),
          monthlyEdgeStrategy: (s.monthly_edge_strategy as any) || 'skip',
          yearlyFeb29Strategy: (s.yearly_feb29_strategy as any) || 'skip',
          darkMode: (localStorage.getItem('themeMode') || 'light') === 'dark'
        })
        setGlobalUntil(s.global_snooze_until)
      } else {
        form.setFieldsValue({
          autostart: false,
          dndEnabled: false,
          dndStart: dayjs('22:00', 'HH:mm'),
          dndEnd: dayjs('07:00', 'HH:mm'),
          monthlyEdgeStrategy: 'skip',
          yearlyFeb29Strategy: 'skip',
          darkMode: (localStorage.getItem('themeMode') || 'light') === 'dark'
        })
        setGlobalUntil(undefined)
      }
    })()
    if (isTauriEnv()) {
      const unlistenPromise = listen('settings:changed', (e) => {
        const p = e.payload as any
        form.setFieldsValue({
          dndEnabled: !!p.dnd_enabled,
          dndStart: dayjs(p.dnd_start || '22:00', 'HH:mm'),
          dndEnd: dayjs(p.dnd_end || '07:00', 'HH:mm'),
          monthlyEdgeStrategy: (p.monthly_edge_strategy as any) || 'skip',
          yearlyFeb29Strategy: (p.yearly_feb29_strategy as any) || 'skip'
        })
        setGlobalUntil(p.global_snooze_until as number | undefined)
      })
      return () => { unlistenPromise.then((un) => un()) }
    }
  }, [])

  React.useEffect(() => {
    const t = setInterval(() => setNowSec(Math.floor(Date.now() / 1000)), 30_000)
    return () => clearInterval(t)
  }, [])

  const onFinish = async (values: SettingsValues) => {
    try {
      setSaving(true)
      if (isTauriEnv()) {
        if (typeof values.autostart === 'boolean') {
          if (values.autostart) await enableAutostart()
          else await disableAutostart()
        }
        const cur = await getSettings()
        await saveSettings({
          dnd_enabled: !!values.dndEnabled,
          dnd_start: values.dndStart ? values.dndStart.format('HH:mm') : undefined,
          dnd_end: values.dndEnd ? values.dndEnd.format('HH:mm') : undefined,
          monthly_edge_strategy: values.monthlyEdgeStrategy,
          yearly_feb29_strategy: values.yearlyFeb29Strategy,
          global_snooze_until: cur.global_snooze_until
        })
      }
      message.success('设置已保存')
    } catch (e) {
      message.error('保存设置失败')
    } finally {
      setSaving(false)
    }
  }

  return (
    <Space direction="vertical" size="large" style={{ width: '100%' }}>
      <Card title="常规设置">
        <Form form={form} layout="vertical" onFinish={onFinish} initialValues={{ autostart: false, dndEnabled: false, dndStart: dayjs('22:00', 'HH:mm'), dndEnd: dayjs('07:00', 'HH:mm') }}>
          <Form.Item label="开机自启" name="autostart" valuePropName="checked">
            <Switch onChange={async (v) => {
              const enabled = await isAutostartEnabled()
              if (v && !enabled) await enableAutostart()
              if (!v && enabled) await disableAutostart()
            }} />
          </Form.Item>
          <Form.Item label="开启免打扰" name="dndEnabled" valuePropName="checked">
            <Switch />
          </Form.Item>
          <Form.Item label="暗色主题" name="darkMode" valuePropName="checked">
            <Switch onChange={(checked) => { const m = checked ? 'dark' : 'light'; localStorage.setItem('themeMode', m); props.onThemeChange?.(m) }} />
          </Form.Item>
          <Form.Item label="免打扰开始时间" name="dndStart">
            <TimePicker format="HH:mm" />
          </Form.Item>
          <Form.Item label="免打扰结束时间" name="dndEnd">
            <TimePicker format="HH:mm" />
          </Form.Item>
          <Form.Item label="每月边界策略" name="monthlyEdgeStrategy" initialValue={'skip'}>
            <Select options={[{ value: 'skip', label: '跳过' }, { value: 'rollover_end', label: '顺延至月末' }]} />
          </Form.Item>
          <Form.Item label="闰年2-29策略" name="yearlyFeb29Strategy" initialValue={'skip'}>
            <Select options={[{ value: 'skip', label: '跳过' }, { value: 'rollover_feb28', label: '顺延至2-28' }]} />
          </Form.Item>
          <Form.Item label="全局暂停">
            <Space>
              <span>当前状态：{globalUntil && globalUntil > nowSec ? `已暂停至 ${dayjs.unix(globalUntil).format('HH:mm')}（剩余 ${Math.max(1, Math.ceil((globalUntil - nowSec) / 60))} 分钟）` : '未开启'}</span>
              <Button onClick={async () => { const s = await getSettings(); const until = Math.floor(Date.now() / 1000) + 30 * 60; await saveSettings({ dnd_enabled: s.dnd_enabled, dnd_start: s.dnd_start, dnd_end: s.dnd_end, monthly_edge_strategy: s.monthly_edge_strategy, yearly_feb29_strategy: s.yearly_feb29_strategy, global_snooze_until: until }); message.success('已全局暂停 30 分钟') }}>暂停30分钟</Button>
              <Button onClick={async () => { const s = await getSettings(); const until = Math.floor(Date.now() / 1000) + 60 * 60; await saveSettings({ dnd_enabled: s.dnd_enabled, dnd_start: s.dnd_start, dnd_end: s.dnd_end, monthly_edge_strategy: s.monthly_edge_strategy, yearly_feb29_strategy: s.yearly_feb29_strategy, global_snooze_until: until }); message.success('已全局暂停 1 小时') }}>暂停1小时</Button>
              <Button onClick={async () => { const s = await getSettings(); await saveSettings({ dnd_enabled: s.dnd_enabled, dnd_start: s.dnd_start, dnd_end: s.dnd_end, monthly_edge_strategy: s.monthly_edge_strategy, yearly_feb29_strategy: s.yearly_feb29_strategy, global_snooze_until: undefined }); message.success('已取消全局暂停') }}>取消暂停</Button>
            </Space>
          </Form.Item>
          <Button type="primary" htmlType="submit" loading={saving}>保存</Button>
        </Form>
      </Card>
    </Space>
  )
}