import { createRouteTranslations } from '../localeProvider'

const en = {
  'guide.eyebrow': 'Documentation',
  'guide.title': 'User Guide',
  'guide.description':
    'How {brand} organizes your files, updates safely, isolates apps, and makes agent work reversible. Detailed chapters are being written as each subsystem settles.',
  'guide.section.title': 'Planned chapters',
  'guide.card1.eyebrow': 'Chapter 01',
  'guide.card1.title': 'Your three folders',
  'guide.card1.description':
    'How user files, app data, and system settings stay separated so resetting or moving machines is predictable.',
  'guide.card2.eyebrow': 'Chapter 02',
  'guide.card2.title': 'Updates and rollback',
  'guide.card2.description':
    'How atomic image updates apply in the background and how to return to the previous system image on any boot.',
  'guide.card3.eyebrow': 'Chapter 03',
  'guide.card3.title': 'Snapshots and backup',
  'guide.card3.description':
    'Continuous local snapshots for undoing mistakes and automatic off-machine backups built into the system.',
  'guide.card4.eyebrow': 'Chapter 04',
  'guide.card4.title': 'Containers and agent workspaces',
  'guide.card4.description':
    'Running isolated development environments and giving agents supervised access to your files without exposing system config.',
} as const

export const useGuideTranslations = createRouteTranslations({ en })
