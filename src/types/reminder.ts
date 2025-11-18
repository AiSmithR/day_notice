export interface ReminderItem {
  id: string
  title: string
  note?: string
  rule: 'daily' | 'workdays' | 'weekly' | 'monthly' | 'yearly'
  timeOfDay: string
  weekday?: number
  dayOfMonth?: number
  month?: number
  enabled?: boolean
}