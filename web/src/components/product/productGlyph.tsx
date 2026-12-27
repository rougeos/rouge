import type { FC } from 'react'
import tiwi from 'tiwi'

//
// Constants.
//

const PATHS = {
  download: 'M12 3v12m-5-5 5 5 5-5M4 15v3a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-3',
  upRight: 'M5 19 19 5M6 5h13v13',
  arrow: 'M21 12H3m7-7-7 7 7 7',
  system: 'M4 4h16q2 0 2 2v10H2V6q0-2 2-2ZM12 16v4m-4 0h8',
  light: 'M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0ZM12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5',
  dark: 'M21 14a9 9 0 0 1-11-11A9.3 9.3 0 1 0 21 14Z',
  star: 'm12 2 3.1 6.3 6.9 1-5 4.9 1.2 6.9-6.2-3.2-6.2 3.2L7 14.2 2 9.3l6.9-1Z',
  train: 'M5 15V6q0-3 3-3h8q3 0 3 3v9q0 2-2 2H7q-2 0-2-2ZM5 10h14M9 14h.01m6 0h.01M8 17l-3 4m11-4 3 4M7 20h10',
  mail: 'M2 6q0-1 2-1h16q2 0 2 1v12q0 1-2 1H4q-2 0-2-1ZM2 6l10 8L22 6',
  map: 'm3 6 6-3 6 3 6-3v15l-6 3-6-3-6 3ZM9 3v15m6-12v15',
  palette: 'M5 8H3v8h2m14-8h2v8h-2M15 10a4 4 0 1 1-8 0 4 4 0 1 1 8 0Zm-1 3 4 5',
  type: 'M4 8V5h16v3m-8-3v15m-4 0h8',
  swatch: 'M3 17V3h8v14a4 4 0 0 1-8 0Zm8-8 5-5 5 5L10 20m-3 1h14v-7h-5M7 17h.01',
  close: 'M6 6l12 12M6 18 18 6',
  speed: 'm13 2-10 12h8l-1 8 11-13h-9Z',
  cloud: 'M7 19h10a5 5 0 0 0 0-10 7 7 0 0 0-13 2 4.1 4.1 0 0 0 3 8Z',
  compass: 'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0Zm-5-5-3 7-7 3 3-7Z',
  agent: 'M11 3q0 9 9 9-9 0-9 9 0-9-9-9 9 0 9-9ZM19 2v5m-2.5-2.5h5',
  down: 'm6 9 6 6 6-6',
  back: 'm15 5-7 7 7 7',
  next: 'm9 5 7 7-7 7',
  sidebar: 'M8.5 4v16M5 4h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V6q0-2 2-2Z',
  top: 'M3 9h18M5 4h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V6q0-2 2-2ZM10 4v5',
  split: 'M12 4v16M5 4h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V6q0-2 2-2Z',
  search: 'M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0Zm-2 5 6 6',
  lock: 'M7 10V7a5 5 0 0 1 10 0v3M6 10h12q2 0 2 2v7q0 2-2 2H6q-2 0-2-2v-7q0-2 2-2ZM12 14v3',
  work: 'M8 7V4h8v3M4 7h16q2 0 2 2v9q0 2-2 2H4q-2 0-2-2V9q0-2 2-2ZM2 12q10 4 20 0M12 13v3',
  personal: 'M4 21V10L12 3l8 7v11h-6v-7h-4v7Z',
  mountain: 'M2 19 9 6l4 7 3-5 6 11ZM7 11l2 2 2-2',
  prism: 'M12 2 22 8v9l-10 5-10-5V8ZM2 8l10 5 10-5m-10 5v9M7 5l10 6',
  code: 'M7 6 1 12l6 6m10-12 6 6-6 6M14 3l-4 18',
  extensions: 'M4 9V5h6a3 3 0 1 1 6 0h4v6a3 3 0 1 0 0 6v3h-6a3 3 0 1 0-6 0H4v-5a3 3 0 1 0 0-6Z',
  keyboard: 'M4 5h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V7q0-2 2-2ZM6 9h.2m3.8 0h.2m3.8 0h.2m3.8 0h.2M6 12h.2m3.8 0h.2m3.8 0h.2m3.8 0h.2M8 15h8',
}

//
// Props.
//

interface ProductGlyphProps {
  readonly name: keyof typeof PATHS
  readonly size?: number
}

//
// Style.
//

const Glyph = tiwi.svg`
  shrink-0
  ${{
    directional: `rtl:-scale-x-100`,
  }}
`

//
// Component.
//

export const ProductGlyph: FC<ProductGlyphProps> = props => {
  const { name, size = 18 } = props

  return (
    <Glyph
      aria-hidden="true"
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      $directional={name === 'arrow' || name === 'next' || name === 'back'}
    >
      <path d={PATHS[name]} />
    </Glyph>
  )
}
