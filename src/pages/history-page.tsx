import { Card, Table, Space, Button, Input, Select, App as AntdApp } from 'antd'
import { useEffect, useState } from 'react'
import dayjs from 'dayjs'
import { listFireLogs, clearFireLogs } from '../services/history'
import type { FireLogItem } from '../services/history'

/** 触发历史页：展示提醒触发记录，并提供清空入口。*/
export default function HistoryPage() {
  const { message } = AntdApp.useApp()
  const isTauriEnv = () => {
    if (typeof window === 'undefined') return false
    const w: any = window as any
    return !!w.__TAURI__ || !!w.__TAURI_INTERNALS__
  }
  const [data, setData] = useState<FireLogItem[]>([])
  const [loading, setLoading] = useState(false)
  const [query, setQuery] = useState('')
  const [actionFilter, setActionFilter] = useState<'all' | 'trigger' | 'completed' | 'snooze' | 'global_snooze' | 'global_snooze_cancel'>('all')
  const reload = async () => {
    try {
      setLoading(true)
      if (!isTauriEnv()) { setData([]); return }
      const items = await listFireLogs(200)
      setData(items)
    } catch (e) {
      message.error('加载历史失败')
    } finally {
      setLoading(false)
    }
  }
  useEffect(() => { reload() }, [])

  const filtered = data.filter((r) => {
    if (query && !r.title.toLowerCase().includes(query.toLowerCase())) return false
    if (actionFilter === 'trigger' && r.action) return false
    if (actionFilter !== 'all' && actionFilter !== 'trigger' && r.action !== actionFilter) return false
    return true
  })
  const [sortOrder, setSortOrder] = useState<'desc' | 'asc'>('desc')
  const dataSource = [...filtered].sort((a, b) => sortOrder === 'desc' ? b.fired_at - a.fired_at : a.fired_at - b.fired_at)

  return (
    <Space direction="vertical" size="large" style={{ width: '100%' }}>
      <Card title="触发历史" extra={
        <Space>
          <Input placeholder="搜索标题" value={query} onChange={(e) => setQuery(e.target.value)} style={{ width: 200 }} />
          <Select value={actionFilter} onChange={(v) => setActionFilter(v)} style={{ width: 160 }} options={[
            { value: 'all', label: '全部动作' },
            { value: 'trigger', label: '普通触发' },
            { value: 'completed', label: '完成' },
            { value: 'snooze', label: '延迟' },
            { value: 'global_snooze', label: '全局暂停' },
            { value: 'global_snooze_cancel', label: '取消全局暂停' }
          ]} />
          <Select value={sortOrder} onChange={(v) => setSortOrder(v)} style={{ width: 140 }} options={[
            { value: 'desc', label: '最新优先' },
            { value: 'asc', label: '最旧优先' }
          ]} />
          <Button danger onClick={async () => { if (!isTauriEnv()) { message.error('当前为浏览器预览，清空仅在桌面环境可用'); return } await clearFireLogs(); await reload() }}>清空</Button>
        </Space>
      }>
        <Table
          rowKey="id"
          dataSource={dataSource}
          pagination={{ pageSize: 10 }}
          loading={loading}
          columns={[
            { title: '标题', dataIndex: 'title' },
            { title: '时间', dataIndex: 'time_of_day' },
            { title: '触发时间', dataIndex: 'fired_at', render: (ts: number) => dayjs.unix(ts).format('YYYY-MM-DD HH:mm') },
            { title: '动作', dataIndex: 'action', render: (v: string | undefined, r: FireLogItem) => {
              if (!v) return '-'
              if (v === 'completed') return '完成'
              if (v === 'snooze') return r.snooze_minutes ? `延迟${r.snooze_minutes}分钟` : '延迟'
              if (v === 'global_snooze') return r.snooze_minutes ? `全局暂停${r.snooze_minutes}分钟` : '全局暂停'
              if (v === 'global_snooze_cancel') return '取消全局暂停'
              return v
            } }
          ]}
        />
      </Card>
    </Space>
  )
}