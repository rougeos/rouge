import type { FC } from 'react'
import tiwi from 'tiwi'

//
// Constants.
//

const PATHS = {
  download: 'M12 3v12m-5-5 5 5 5-5M4 15v3a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-3',
  upRight: 'M5 19 19 5M6 5h13v13',
  down: 'm6 9 6 6 6-6',
  back: 'm15 5-7 7 7 7',
  next: 'm9 5 7 7-7 7',
  menu: 'M3 7h18M3 17h18',
  close: 'M5 5l14 14M19 5 5 19',
  reload: 'M20 10a8 8 0 1 0-.6 6M20 4v6h-6',
  share: 'M12 15V2m-4 4 4-4 4 4M7 10H4v11h16V10h-3',
  star: 'm12 2 3.1 6.4 7 1-5.1 5 1.2 7-6.2-3.3-6.2 3.3 1.2-7-5.1-5 7-1Z',
  sidebar: 'M8.5 4v16M5 4h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V6q0-2 2-2Z',
  top: 'M3 9h18M5 4h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V6q0-2 2-2ZM10 4v5',
  split: 'M12 4v16M5 4h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V6q0-2 2-2Z',
  search: 'M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0Zm-2 5 6 6',
  lock: 'M7 10V7a5 5 0 0 1 10 0v3M6 10h12q2 0 2 2v7q0 2-2 2H6q-2 0-2-2v-7q0-2 2-2ZM12 14v3',
  work: 'M8 7V4h8v3M4 7h16q2 0 2 2v9q0 2-2 2H4q-2 0-2-2V9q0-2 2-2ZM2 12q10 4 20 0M12 13v3',
  research: 'M9 3h6m-5 0v7l-6 9q-1 2 1 2h14q2 0 1-2l-6-9V3M7 15h10',
  personal: 'M4 21V10L12 3l8 7v11h-6v-7h-4v7Z',
  mountain: 'M2 19 9 6l4 7 3-5 6 11ZM7 11l2 2 2-2',
  notes: 'M6 3h12q2 0 2 2v14q0 2-2 2H6q-2 0-2-2V5q0-2 2-2ZM8 8h8m-8 4h8m-8 4h5',
  prism: 'M12 2 22 8v9l-10 5-10-5V8ZM2 8l10 5 10-5m-10 5v9M7 5l10 6',
  code: 'M7 6 1 12l6 6m10-12 6 6-6 6M14 3l-4 18',
  extensions: 'M4 9V5h6a3 3 0 1 1 6 0h4v6a3 3 0 1 0 0 6v3h-6a3 3 0 1 0-6 0H4v-5a3 3 0 1 0 0-6Z',
  keyboard: 'M4 5h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V7q0-2 2-2ZM6 9h.2m3.8 0h.2m3.8 0h.2m3.8 0h.2M6 12h.2m3.8 0h.2m3.8 0h.2m3.8 0h.2M8 15h8',
  profile: 'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0ZM6 19a6 6 0 0 1 12 0M15 9a3 3 0 1 1-6 0 3 3 0 1 1 6 0Z',
  plus: 'M12 5v14M5 12h14',
  check: 'm4 12 5 5L20 6',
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
      $directional={name === 'next' || name === 'back'}
    >
      <path d={PATHS[name]} />
    </Glyph>
  )
}
