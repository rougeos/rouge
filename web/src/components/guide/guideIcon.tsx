import type { FC } from 'react'
import tiwi from 'tiwi'

//
// Constants.
//

// The second path picks out the part of each drawing used in the chapter.
const DRAWINGS = {
  desktop: ['M3 6a2 2 0 0 1 2-2h22a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM13 24l-1 4h8l-1-4M9 28h14', 'M7 19l6-7 4 5 3-3 5 5M23 9a1 1 0 1 1-2 0 1 1 0 0 1 2 0'],
  home: ['M3 12V7a2 2 0 0 1 2-2h7l3 3h11a2 2 0 0 1 2 2v2M3 12h25a2 2 0 0 1 2 2l-2 11a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2L2 14a2 2 0 0 1 1-2z', 'M8 8h3M20 22h4'],
  safety: ['M16 2q5 4 12 5v7q0 10-12 16Q4 24 4 14V7q7-1 12-5z', 'M10.5 15.5l4 4 7.5-8'],
  updates: ['M4 14A12 12 0 0 1 25 8l2 3M28 18A12 12 0 0 1 7 24l-2-3M27 4v7h-7M5 28v-7h7', 'M16 10v12m-5-5 5 5 5-5'],
  snapshots: ['M4 12a12.5 12.5 0 1 1 .5 10M3 5v8h8', 'M16 9v8l5 3'],
  agents: ['M6 8.5h20a3 3 0 0 1 3 3v12a3 3 0 0 1-3 3H6a3 3 0 0 1-3-3v-12a3 3 0 0 1 3-3zM16 8V3m-2 0h4', 'M10 14v4m12-4v4m-9 3.5q3 2 6 0'],
  expand: ['M5 13V5h8m6 0h8v8m0 6v8h-8m-6 0H5v-8'],
  close: ['M7 7l18 18M7 25 25 7'],
  check: ['M5 16l7 7L27 8'],
  arrow: ['M6 16h20M17 7l9 9-9 9'],
  up: ['M16 27V5M7 14l9-9 9 9'],
  lock: ['M9 13V9a7 7 0 1 1 14 0v4M6 13h20v15H6zM16 19v3'],
  mic: ['M11 8a5 5 0 1 1 10 0v7a5 5 0 0 1-10 0zM7 15a9 9 0 0 0 18 0M16 24v5M12 29h8'],
  drive: ['M4 18 8 6h16l4 12v8H4zM4 18h24M22 22h1M17 22h1'],
  move: ['M3 16h26M16 3v26M12 7l4-4 4 4M12 25l4 4 4-4M7 12l-4 4 4 4m18-8 4 4-4 4'],
  file: ['M7 3h12l6 6v20H7zM18 3v8h7M12 16h8m-8 5h6'],
  photo: ['M4 5h24v22H4zM4 21l8-9 7 8 3-4 6 7M22 11h.1'],
  mail: ['M3 6h26v20H3zM3 7l13 11L29 7'],
  compass: ['M30 16a14 14 0 1 1-28 0 14 14 0 0 1 28 0ZM16 2v3m0 22v3M2 16h3m22 0h3', 'M23 9l-4.5 9.5L9 23l4.5-9.5zM14 14l4 4'],
  battery: ['M3 9h23v14H3zM30 14v4M7 13v6m4-6v6m4-6v6m4-6v6'],
  pause: ['M9 5h3v22H9zM20 5h3v22h-3z'],
  signal: ['M3 11q13-12 26 0M8 16q8-8 16 0M12 21q4-4 8 0M16 26h.1'],
  stop: ['M7 7h18v18H7z'],
} as const

//
// Props.
//

interface GuideIconProps {
  readonly name: keyof typeof DRAWINGS
  readonly size?: number
  readonly isIllustrated?: boolean
}

//
// Style.
//

const Drawing = tiwi.svg`
  shrink-0
  overflow-visible
`

const Detail = tiwi.path`
  ${{
    gold: `
      stroke-accent
      [stroke-width:2.5]
    `,
  }}
`

//
// Component.
//

export const GuideIcon: FC<GuideIconProps> = props => {
  const { name, size = 20, isIllustrated } = props
  const [outline, detail] = DRAWINGS[name]

  return (
    <Drawing
      aria-hidden="true"
      viewBox="0 0 32 32"
      width={size}
      height={size}
      fill="none"
      stroke="currentColor"
      strokeLinecap="round"
      strokeLinejoin="round"
      strokeWidth={isIllustrated ? 1.65 : 2.2}
    >
      <path d={outline} />
      {detail && <Detail d={detail} $gold={isIllustrated} />}
    </Drawing>
  )
}
