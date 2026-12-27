// Local pages for the interactive window. The first tab in each profile
// has a second page so Back and Forward survive both layout changes.
export const PROFILES = {
  personal: ['journal', 'train', 'map', 'mail'],
  studio: ['prism', 'code', 'type', 'color'],
} as const

export type Profile = keyof typeof PROFILES
export type Site = (typeof PROFILES)[Profile][number]
export type Page = Site | 'huts' | 'process'

export const PAGES = {
  journal: { title: 'journalTitle', url: 'traverse.example/dolomites' },
  huts: { title: 'huts', url: 'traverse.example/dolomites/huts' },
  train: { title: 'trainTab', url: 'rail.example/bolzano' },
  map: { title: 'mapTab', url: 'trails.example/gardena' },
  mail: { title: 'mailTab', url: 'letters.example/inbox' },
  prism: { title: 'prismTab', url: 'prism.example/studies' },
  process: { title: 'process', url: 'prism.example/studies/process' },
  code: { title: 'codeTab', url: 'forge.example/gallery' },
  type: { title: 'typeTab', url: 'type.example/serif' },
  color: { title: 'colorTab', url: 'swatches.example/spring' },
} as const
