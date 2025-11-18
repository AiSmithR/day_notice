import { Button, Form, Input, TimePicker, Select, Space, Table, Empty, Card, InputNumber, Switch, App as AntdApp } from 'antd'
import dayjs from 'dayjs'
import { useEffect, useState } from 'react'
import { createReminder, listReminders, removeReminder, setReminderEnabled, updateReminder } from '../services/reminders'
import { sendNotify } from '../services/notifications'
import type { ReminderItem } from '../types/reminder'

interface FormValues { title: string; time?: dayjs.Dayjs; rule?: ReminderItem['rule']; weekday?: number; dayOfMonth?: number; month?: number; note?: string }

/** 提醒列表页：提供新增提醒表单与列表管理。*/
export default function RemindersPage() {
  const { message } = AntdApp.useApp()
  const isTauriEnv = () => {
    if (typeof window === 'undefined') return false
    const w: any = window as any
    return !!w.__TAURI__ || !!w.__TAURI_INTERNALS__
  }
  const [form] = Form.useForm<FormValues>()
  const [data, setData] = useState<ReminderItem[]>([])
  const [loading, setLoading] = useState(false)
  const [query, setQuery] = useState('')
  const [ruleFilter, setRuleFilter] = useState<ReminderItem['rule'] | 'all'>('all')
  const [statusFilter, setStatusFilter] = useState<'all' | 'enabled' | 'disabled'>('all')
  const [editingId, setEditingId] = useState<string | null>(null)

  const reload = async () => {
    try {
      setLoading(true)
      if (!isTauriEnv()) { setData([]); return }
      const items = await listReminders()
      setData(items)
    } catch (e) {
      message.error('加载提醒列表失败')
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => { reload() }, [])

  const onFinish = async (values: FormValues) => {
    try {
      if (!isTauriEnv()) { message.error('当前为浏览器预览，创建仅在桌面环境可用'); return }
      const time = values.time ? dayjs(values.time).format('HH:mm') : undefined
      if (editingId) {
        const target = data.find(d => d.id === editingId)
        if (!target) throw new Error('记录不存在')
        await updateReminder({
          id: editingId,
          title: values.title,
          note: values.note,
          rule: (values.rule || target.rule) as any,
          timeOfDay: time || target.timeOfDay,
          weekday: values.weekday,
          dayOfMonth: values.dayOfMonth,
          month: values.month
        })
      } else {
        await createReminder({
          title: values.title,
          note: values.note,
          rule: values.rule || 'daily',
          timeOfDay: time || '08:00',
          weekday: values.weekday,
          dayOfMonth: values.dayOfMonth,
          month: values.month
        })
      }
      await reload()
      message.success('已创建提醒')
      try { await sendNotify({ title: '提醒已创建', body: values.title }) } catch {}
      form.resetFields(); setEditingId(null)
    } catch (e) {
      message.error('创建提醒失败')
    }
  }

  const onDelete = async (id: string) => {
    try {
      if (!isTauriEnv()) { message.error('当前为浏览器预览，删除仅在桌面环境可用'); return }
      await removeReminder(id)
      await reload()
      message.success('已删除')
    } catch (e) {
      message.error('删除失败')
    }
  }

  const onEdit = (record: ReminderItem) => {
    setEditingId(record.id)
    form.setFieldsValue({
      title: record.title,
      note: record.note,
      rule: record.rule,
      time: dayjs(record.timeOfDay, 'HH:mm'),
      weekday: record.weekday,
      dayOfMonth: record.dayOfMonth,
      month: record.month
    })
  }

  const filtered = data.filter((r) => {
    if (query && !r.title.toLowerCase().includes(query.toLowerCase())) return false
    if (ruleFilter !== 'all' && r.rule !== ruleFilter) return false
    if (statusFilter === 'enabled' && r.enabled === false) return false
    if (statusFilter === 'disabled' && r.enabled !== false) return false
    return true
  })

  return (
    <Space direction="vertical" size="large" style={{ width: '100%' }}>
      <Card title="新增提醒">
        <Form form={form} layout="vertical" onFinish={onFinish}>
          <Form.Item label="标题" name="title" rules={[{ required: true }]}> 
            <Input placeholder="例如：喝水" />
          </Form.Item>
          <Form.Item label="时间" name="time" rules={[{ required: true }]}> 
            <TimePicker format="HH:mm" />
          </Form.Item>
          <Form.Item label="重复" name="rule" initialValue="daily"> 
            <Select
              options={[
                { value: 'daily', label: '每天' },
                { value: 'workdays', label: '工作日' },
                { value: 'weekly', label: '每周' },
                { value: 'monthly', label: '每月' },
                { value: 'yearly', label: '每年' }
              ]}
            />
          </Form.Item>
          <Form.Item noStyle shouldUpdate={(prev, cur) => prev.rule !== cur.rule}>
            {({ getFieldValue }) => {
              const rule = getFieldValue('rule')
              if (rule === 'weekly') {
                return (
                  <Form.Item label="星期" name="weekday" rules={[{ required: true, message: '请选择星期' }]}> 
                    <Select
                      options={[
                        { value: 1, label: '周一' },
                        { value: 2, label: '周二' },
                        { value: 3, label: '周三' },
                        { value: 4, label: '周四' },
                        { value: 5, label: '周五' },
                        { value: 6, label: '周六' },
                        { value: 7, label: '周日' }
                      ]}
                    />
                  </Form.Item>
                )
              }
              if (rule === 'monthly') {
                return (
                  <Form.Item label="每月第几天" name="dayOfMonth" rules={[{ required: true, message: '请输入 1-31' }]}> 
                    <InputNumber min={1} max={31} style={{ width: 160 }} placeholder="1-31" />
                  </Form.Item>
                )
              }
              if (rule === 'yearly') {
                return (
                  <Space>
                    <Form.Item label="月份" name="month" rules={[{ required: true, message: '请选择月份' }]}> 
                      <Select
                        style={{ width: 120 }}
                        options={Array.from({ length: 12 }, (_, i) => ({ value: i + 1, label: `${i + 1} 月` }))}
                      />
                    </Form.Item>
                    <Form.Item label="第几天" name="dayOfMonth" rules={[{ required: true, message: '请输入 1-31' }]}> 
                      <InputNumber min={1} max={31} style={{ width: 160 }} placeholder="1-31" />
                    </Form.Item>
                  </Space>
                )
              }
              return null
            }}
          </Form.Item>
          <Form.Item label="备注" name="note"> 
            <Input.TextArea rows={3} />
          </Form.Item>
          <Space>
            <Button type="primary" htmlType="submit">保存</Button>
            <Button htmlType="reset">重置</Button>
          </Space>
        </Form>
      </Card>

      <Card title="提醒列表" extra={
        <Space>
          <Input placeholder="搜索标题" value={query} onChange={(e) => setQuery(e.target.value)} style={{ width: 200 }} />
          <Select value={ruleFilter} onChange={(v) => setRuleFilter(v)} style={{ width: 140 }} options={[
            { value: 'all', label: '全部规则' },
            { value: 'daily', label: '每天' },
            { value: 'workdays', label: '工作日' },
            { value: 'weekly', label: '每周' },
            { value: 'monthly', label: '每月' },
            { value: 'yearly', label: '每年' }
          ]} />
          <Select value={statusFilter} onChange={(v) => setStatusFilter(v)} style={{ width: 140 }} options={[
            { value: 'all', label: '全部状态' },
            { value: 'enabled', label: '启用' },
            { value: 'disabled', label: '停用' }
          ]} />
          {editingId && <Button onClick={() => { setEditingId(null); form.resetFields() }}>取消编辑</Button>}
        </Space>
      }>
        {data.length === 0 ? (
          <Empty description="暂无提醒" />
        ) : (
          <Table
            rowKey="id"
            dataSource={filtered}
            pagination={false}
            loading={loading}
            columns={[
              { title: '标题', dataIndex: 'title' },
              { title: '时间', dataIndex: 'timeOfDay' },
              { title: '规则', dataIndex: 'rule', render: (v: ReminderItem['rule'], r: ReminderItem) => {
                if (v === 'weekly' && r.weekday) return `${v}(${['','周一','周二','周三','周四','周五','周六','周日'][r.weekday]})`
                if (v === 'monthly' && r.dayOfMonth) return `${v}(每月第 ${r.dayOfMonth} 天)`
                if (v === 'yearly' && r.month && r.dayOfMonth) return `${v}(${r.month} 月第 ${r.dayOfMonth} 天)`
                return v
              } },
              { title: '备注', dataIndex: 'note' },
              { title: '启用', dataIndex: 'enabled', render: (v: boolean | undefined, r: ReminderItem) => (
                <Switch checked={!!v} onChange={async (checked) => { try { await setReminderEnabled(r.id, checked); const items = await listReminders(); setData(items) } catch { message.error('设置启用状态失败') } }} />
              ) },
              {
                title: '操作',
                render: (_, record: ReminderItem) => (
                  <Space>
                    <Button onClick={() => onEdit(record)}>编辑</Button>
                    <Button danger onClick={() => onDelete(record.id)}>删除</Button>
                  </Space>
                )
              }
            ]}
          />
        )}
      </Card>
    </Space>
  )
}