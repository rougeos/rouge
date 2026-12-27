import type { FC } from 'react'
import tiwi from 'tiwi'

//
// Constants.
//

const PATHS = {
  code: 'M7 6 1 12l6 6m10-12 6 6-6 6M14 3l-4 18',
  chip: 'M5 5h14v14H5zM9 9h6v6H9zM8 2v3m4-3v3m4-3v3M8 19v3m4-3v3m4-3v3M2 8h3m-3 4h3m-3 4h3m14-8h3m-3 4h3m-3 4h3',
  book: 'M12 6q-4-3-10-1v14q6-2 10 1 4-3 10-1V5q-6-2-10 1v14',
  box: 'M12 2 2 7v10l10 5 10-5V7L12 2ZM2 7l10 5 10-5m-10 5v10M7 4.5l10 5v4',
  disk: 'M3 15 6 5q.2-1 2-1h8q1.8 0 2 1l3 10M6 14h12a3 3 0 0 1 0 6H6a3 3 0 0 1 0-6ZM16 17h1',
  keyboard: 'M4 5h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V7q0-2 2-2ZM6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 15h8',
  globe: 'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0ZM2 12h20M12 2C6 7 6 17 12 22 18 17 18 7 12 2Z',
  windows: 'M6 6V5q0-2 2-2h12q2 0 2 2v10q0 2-2 2h-1M4 8h11q2 0 2 2v9q0 2-2 2H4q-2 0-2-2v-9q0-2 2-2ZM2 12h15',
  type: 'M2 19 8 4l6 15m-10-5h8m10 5v-6a3 3 0 0 0-5-2m5 3h-3a2.5 2.5 0 1 0 3 2',
  heart: 'M12 21 4 13C-2 6 6 0 12 7c6-7 14-1 8 6Z',
  lock: 'M7 10V7a5 5 0 1 1 10 0v3M6 10h12q2 0 2 2v7q0 2-2 2H6q-2 0-2-2v-7q0-2 2-2Zm6 5v2',
  desktop: 'M4 4h16q2 0 2 2v9q0 2-2 2H4q-2 0-2-2V6q0-2 2-2Zm8 13v4m-4 0h8',
  account: 'M16 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0ZM4 21a8 7 0 1 1 16 0Z',
  photo: 'M4 3h16q2 0 2 2v14q0 2-2 2H4q-2 0-2-2V5q0-2 2-2ZM2 17l6-7 6 6 3-3 5 5M17 8a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0Z',
  folder: 'M2 8V6q0-2 2-2h5l3 3h8q2 0 2 2v9q0 2-2 2H4q-2 0-2-2V8Zm0 2h20',
  update: 'M3 10a9 9 0 0 1 16-4l2 2m0-5v5h-5m5 6a9 9 0 0 1-16 4l-2-2m0 5v-5h5m4-9v9m-4-4 4 4 4-4',
  history: 'M3 4v6h6M3 10a9 9 0 1 1 1 7m8-10v5l4 2',
  exit: 'M3 9h6V3m6 0v6h6m0 6h-6v6m-6 0v-6H3',
  home: 'M2 11 12 2l10 9m-18-2v12h6v-7h4v7h6V9',
  check: 'M5 12l5 5 9-10',
  camera: 'M4 6h10q2 0 2 2v8q0 2-2 2H4q-2 0-2-2V8q0-2 2-2Zm12 4 6-4v12l-6-4',
  info: 'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0ZM12 11v6m0-10v.2',
  arrow: 'M4 12h16m-6-6 6 6-6 6',
}

//
// Props.
//

export interface AudienceIconProps {
  readonly name: keyof typeof PATHS
  readonly size?: number
}

//
// Style.
//

const Drawing = tiwi.svg`
  shrink-0
  ${{
    directional: `rtl:-scale-x-100`,
  }}
`

//
// Component.
//

export const AudienceIcon: FC<AudienceIconProps> = props => {
  const { name, size = 24 } = props

  return (
    <Drawing
      aria-hidden="true"
      viewBox="0 0 24 24"
      width={size}
      height={size}
      fill="none"
      stroke="currentColor"
      strokeWidth={1.8}
      strokeLinecap="round"
      strokeLinejoin="round"
      $directional={name === 'arrow'}
    >
      <path d={PATHS[name]} />
    </Drawing>
  )
}
