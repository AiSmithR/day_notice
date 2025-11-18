/** 通知服务：封装系统通知权限与发送。*/
import { isPermissionGranted, requestPermission, sendNotification } from '@tauri-apps/plugin-notification'

/** 发送系统通知。前置条件：插件权限可用；异常在调用处处理。*/
export async function sendNotify(opts: { title: string; body?: string }) {
  let granted = await isPermissionGranted()
  if (!granted) {
    const permission = await requestPermission()
    granted = permission === 'granted'
  }
  if (granted) {
    sendNotification({ title: opts.title, body: opts.body })
  }
}