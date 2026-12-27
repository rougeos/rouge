import type { FC } from 'react'
import tiwi from 'tiwi'

//
// Props.
//

interface SiteArrowProps {
  readonly direction: 'start' | 'end' | 'external'
}

//
// Style.
//

const Glyph = tiwi.svg`
  size-4
  shrink-0

  ${{
    direction: {
      start: `
        rotate-180
        rtl:rotate-0
      `,
      end: `
        rtl:rotate-180
      `,
      external: `
        size-3.5
      `,
    },
  }}
`

//
// Component.
//

export const SiteArrow: FC<SiteArrowProps> = props => {
  const { direction } = props

  return (
    <Glyph
      $direction={direction}
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d={direction === 'external' ? 'M3.75 12.25l8.5-8.5m-7 0h7v7' : 'M2 8h12m-5-5 5 5-5 5'} />
    </Glyph>
  )
}
