import type { FC } from 'react'
import tiwi from 'tiwi'

//
// Props.
//

interface GuideMarkProps {
  readonly isSmall?: boolean
}

//
// Style.
//

const Monogram = tiwi.svg`
  h-auto
  w-[48cqi]
  text-[color:var(--foil)]
  drop-shadow-[0_1px_0_light-dark(#fff,#000)]
  ${{
    small: `w-[16cqi]`,
  }}
`

//
// Component.
//

export const GuideMark: FC<GuideMarkProps> = props => {
  const { isSmall } = props

  // Parallel impressions follow the shoulder of the letter, then fan out at the fold.
  const lines = isSmall ? 7 : 17
  return (
    <Monogram $small={isSmall} viewBox="0 0 240 260" fill="none" stroke="currentColor" aria-hidden="true">
      {Array.from({ length: lines }, (_, index) => {
        const inset = 48 * index / (lines - 1)
        const radius = 79 - inset
        return (
          <path
            key={index}
            strokeWidth={isSmall ? 4 : 1.35}
            d={`M${12 + inset} 252V${8 + inset}H135a${radius} ${radius} 0 0 1 0 ${radius * 2}H${87 + inset}L${169 + inset * 1.35} 252`}
          />
        )
      })}
    </Monogram>
  )
}
