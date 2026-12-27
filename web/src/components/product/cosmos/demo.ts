export const PROFILES = {
  personal: {
    favorites: ['kettle', 'skerry', 'mail', 'calendar'],
    today: ['timetable', 'booking', 'tides', 'bikes'],
    start: 'kettle',
  },
  work: {
    favorites: ['mail', 'calendar', 'planning', 'expenses'],
    today: ['invoice', 'newsletter', 'room'],
    start: 'planning',
  },
  studio: {
    favorites: ['type', 'proofs', 'quotes'],
    today: ['paper', 'poster'],
    start: 'type',
  },
} as const

export type Profile = keyof typeof PROFILES
export type Tab = (typeof PROFILES)[Profile]['favorites' | 'today'][number]
export type Position = 'left' | 'top'
export type Command = 'bar' | 'palette'
export type Step = 'save' | 'wander' | 'return'
export type Scene = 'hero' | 'matrix' | 'agents' | Step
export type AgentStatus = 'working' | 'ready' | 'stopped'

export const ADDRESSES = {
  kettle: 'kettlecrumb.example',
  sourdough: 'kettlecrumb.example/sourdough',
  rye: 'kettlecrumb.example/rye',
  timetable: 'skerry.example/summer',
  booking: 'mail.example/booking',
  mail: 'mail.example/lunch',
  planning: 'work.example/q3',
  type: 'studio.example/type',
} as const

export type Page = keyof typeof ADDRESSES
