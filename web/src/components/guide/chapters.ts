export const CHAPTERS = [
  { id: 'desktop', number: '01' },
  { id: 'home', number: '02' },
  { id: 'safety', number: '03' },
  { id: 'updates', number: '04' },
  { id: 'snapshots', number: '05' },
  { id: 'agents', number: '06' },
] as const

export type ChapterId = (typeof CHAPTERS)[number]['id']
