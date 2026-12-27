import type { FC } from 'react'
import tiwi from 'tiwi'

//
// Constants.
//

const PATHS = {
  files: 'M3 6Q3 4 5 4H10L13 7H26Q29 7 29 10V24Q29 27 26 27H6Q3 27 3 24ZM3 12H29',
  preview: 'M5 5H27Q29 5 29 7V25Q29 27 27 27H5Q3 27 3 25V7Q3 5 5 5ZM3 23L12 13L18 20L22 16L29 23M23 10a2 2 0 1 1-4 0a2 2 0 1 1 4 0',
  sleep: 'M26 20A12 12 0 0 1 12 5A12 12 0 1 0 26 20ZM22 4V12M18 8H26',
  display: 'M5 5H27Q29 5 29 7V21Q29 23 27 23H5Q3 23 3 21V7Q3 5 5 5ZM16 23V27M10 27H22M12 18L16 9L20 18M14 15H18',
  language: 'M2 8H18M10 4V8M15 8Q14 18 4 22M6 12Q8 17 14 20M16 27L22 12L28 27M18 23H26',
  apps: 'M3 9L16 17L29 9M6 6H26Q29 6 29 9V23Q29 26 26 26H6Q3 26 3 23V9Q3 6 6 6Z',
  private: 'M8 13H24Q26 13 26 15V25Q26 28 23 28H9Q6 28 6 25V15Q6 13 8 13ZM10 13V10A6 6 0 0 1 22 10V13M16 19V22',
  open: 'M9 9L2 16L9 23M23 9L30 16L23 23M19 4L13 28',
  frozen: 'M11 9L23 16L11 23ZM4 10V5H9M23 5H28V10M28 22V27H23M9 27H4V22',
  mic: 'M11 8A5 5 0 0 1 21 8V15A5 5 0 0 1 11 15ZM6 15A10 10 0 0 0 26 15M16 25V29',
  drive: 'M4 20L16 6L28 20ZM5 26H27',
  login: 'M16 3V14M9 7A12 12 0 1 0 23 7',
  assistant: 'M5 13Q5 10 9 10H23Q27 10 27 13V24Q27 27 23 27H9Q5 27 5 24ZM16 10V4M13 4H19M11 16V18M21 16V18M14 22Q16 23.5 18 22',
  history: 'M4 14A12 12 0 1 1 5 21M4 7V14H11M16 9V16L21 19',
  check: 'M5 16L13 24L27 8',
  next: 'M12 7L21 16L12 25',
  external: 'M7 25L25 7M8 7H25V24',
  camera: 'M6 7H18Q21 7 21 10V22Q21 25 18 25H6Q3 25 3 22V10Q3 7 6 7ZM21 13L29 8V24L21 19',
} as const

//
// Props.
//

interface HomeIconProps {
  readonly name: keyof typeof PATHS
  readonly isTile?: boolean
}

//
// Style.
//

const Tile = tiwi.span`
  grid
  size-[1em]
  shrink-0
  place-items-center
  rounded-[29%]
  bg-linear-to-b
  from-(--top)
  to-(--base)
  shadow-[inset_0_1px_2px_#ffffff90,inset_0_-2px_4px_#0001,0_4px_9px_#0002]
  [--top:#66afff]
  [--base:#1451df]

  ${{
    color: {
      violet: `
        [--top:#bb91ff]
        [--base:#5632d4]
      `,
      coral: `
        [--top:#ffb15c]
        [--base:#ed4328]
      `,
      jade: `
        [--top:#59dabe]
        [--base:#028055]
      `,
      night: `
        [--top:#6b7491]
        [--base:#161d38]
      `,
      sky: `
        [--top:#22d5ee]
        [--base:#0061a7]
      `,
    },
  }}
`

const COLORS: Partial<Record<HomeIconProps['name'], React.ComponentProps<typeof Tile>['$color']>> = {
  preview: 'coral',
  sleep: 'violet',
  language: 'jade',
  apps: 'coral',
  private: 'night',
  open: 'sky',
  mic: 'coral',
  assistant: 'violet',
  check: 'jade',
  frozen: 'night',
  drive: 'sky',
}

const Symbol = tiwi.svg`
  size-[1em]
  shrink-0
  fill-none
  stroke-current

  ${{
    tile: `
      size-[60%]
      stroke-white
    `,
  }}
`

//
// Component.
//

export const HomeIcon: FC<HomeIconProps> = props => {
  const { name, isTile } = props
  const glyph = (
    <Symbol $tile={isTile} aria-hidden="true" viewBox="0 0 32 32" strokeWidth={2.2} strokeLinecap="round" strokeLinejoin="round">
      <path d={PATHS[name]} />
    </Symbol>
  )

  if (!isTile) {
    return glyph
  }

  return <Tile $color={COLORS[name]} aria-hidden="true">{glyph}</Tile>
}
