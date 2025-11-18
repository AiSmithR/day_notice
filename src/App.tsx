import React from 'react'
import { ConfigProvider, Layout, Menu, Modal, Space, Button, App as AntdApp, theme } from 'antd'
import {
  CalendarOutlined,
  ProfileOutlined,
  SettingOutlined
} from '@ant-design/icons'
import { useEffect, useState } from 'react'
import { listen } from '@tauri-apps/api/event'
import { invoke } from '@tauri-apps/api/core'
import RemindersPage from './pages/reminders-page'
import SettingsPage from './pages/settings-page'
import HistoryPage from './pages/history-page'

/** 应用主框架：侧边导航与页面切换。*/
function MainContent(props: { themeMode: 'light' | 'dark'; setThemeMode: (m: 'light' | 'dark') => void }) {
  const [activeKey, setActiveKey] = useState('reminders')
  const [actionVisible, setActionVisible] = useState(false)
  const [fire, setFire] = useState<{ id: string; title: string; time_of_day: string; rule: string } | null>(null)
  const { message } = AntdApp.useApp()

  useEffect(() => {
    const isTauriEnv = () => {
      if (typeof window === 'undefined') return false
      const w: any = window as any
      return !!w.__TAURI__ || !!w.__TAURI_INTERNALS__
    }
    if (!isTauriEnv()) return
    const unlistenPromise = listen('reminder:fire', (e) => {
      const p = e.payload as any
      setFire({ id: p.id, title: p.title, time_of_day: p.time_of_day, rule: p.rule })
      setActionVisible(true)
    })
    return () => { unlistenPromise.then((un) => un()) }
  }, [])

  const snooze = async (minutes: number) => {
    if (!fire) return
    const isTauriEnv = () => {
      if (typeof window === 'undefined') return false
      const w: any = window as any
      return !!w.__TAURI__ || !!w.__TAURI_INTERNALS__
    }
    if (!isTauriEnv()) return
    await invoke('snooze_reminder', { id: fire.id, minutes })
    message.success(`已暂停提醒 ${minutes} 分钟`)
    setActionVisible(false)
  }
  const complete = async () => {
    if (!fire) return
    const isTauriEnv = () => {
      if (typeof window === 'undefined') return false
      const w: any = window as any
      return !!w.__TAURI__ || !!w.__TAURI_INTERNALS__
    }
    if (!isTauriEnv()) return
    await invoke('complete_reminder', { id: fire.id })
    message.success('已完成')
    setActionVisible(false)
  }

  return (
    <Layout style={{ height: '100vh' }}>
      <Layout.Sider width={220} theme={props.themeMode === 'dark' ? 'dark' : 'light'} style={{ height: '100vh', position: 'sticky', top: 0 }}>
        <div style={{ height: 48, display: 'flex', alignItems: 'center', paddingLeft: 16, fontWeight: 600 }}>每日提醒</div>
        <Menu
          selectedKeys={[activeKey]}
          onClick={({ key }) => setActiveKey(String(key))}
          items={[
            { key: 'reminders', icon: <CalendarOutlined />, label: '提醒列表' },
            { key: 'history', icon: <ProfileOutlined />, label: '触发历史' },
            { key: 'settings', icon: <SettingOutlined />, label: '设置' }
          ]}
        />
      </Layout.Sider>
      <Layout.Content style={{ padding: 24, height: '100vh', overflowY: 'auto' }}>
        {activeKey === 'reminders' ? <RemindersPage /> : activeKey === 'history' ? <HistoryPage /> : <SettingsPage onThemeChange={(m) => { props.setThemeMode(m); localStorage.setItem('themeMode', m) }} />}
        <Modal open={actionVisible} onCancel={() => setActionVisible(false)} footer={null} title={fire ? `提醒：${fire.title}` : '提醒'}>
          <Space>
            <Button onClick={complete}>完成</Button>
            <Button onClick={() => snooze(5)}>稍后5分钟</Button>
            <Button onClick={() => snooze(10)}>稍后10分钟</Button>
            <Button onClick={() => snooze(30)}>稍后30分钟</Button>
          </Space>
        </Modal>
      </Layout.Content>
    </Layout>
  )
}

export default function App() {
  const [themeMode, setThemeMode] = useState<'light' | 'dark'>(() => (localStorage.getItem('themeMode') as 'light' | 'dark') || 'light')
  return (
    <ConfigProvider theme={{ algorithm: themeMode === 'dark' ? theme.darkAlgorithm : theme.defaultAlgorithm }}>
      <AntdApp>
        <ErrorBoundary>
          <MainContent themeMode={themeMode} setThemeMode={setThemeMode} />
        </ErrorBoundary>
      </AntdApp>
    </ConfigProvider>
  )
}

class ErrorBoundary extends React.Component<any, { hasError: boolean }> {
  constructor(props: any) { super(props); this.state = { hasError: false } }
  static getDerivedStateFromError(_: any) { return { hasError: true } }
  componentDidCatch(_: any, __: any) {}
  render() { if (this.state.hasError) { return React.createElement('div', { style: { padding: 24 } }, React.createElement('h3', null, '页面发生错误'), React.createElement('button', { onClick: () => location.reload() }, '重新加载')) } return this.props.children }
}