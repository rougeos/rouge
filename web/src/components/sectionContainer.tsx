import type { FC, ReactNode } from 'react'
import tiwi from 'tiwi'

//
// Props.
//

interface SectionContainerProps {
  readonly id?: string
  readonly width?: 'narrow' | 'default' | 'wide'
  readonly spacing?: 'compact' | 'default' | 'hero'
  readonly surface?: 'primary' | 'subtle' | 'transparent'
  readonly hasTopBorder?: boolean
  readonly ariaLabel?: string
  readonly children: ReactNode
}

//
// Style.
//

const Section = tiwi.section`
  scroll-mt-14

  ${{
    $defaultVariants: {
      surface: 'primary',
    },
    surface: {
      primary: `
        bg-surface-1
      `,
      subtle: `
        bg-surface-2
      `,
      transparent: `
        bg-transparent
      `,
    },
    bordered: `
      border-t
      border-line-0
    `,
  }}
`

const Inner = tiwi.div`
  mx-auto
  w-full
  px-4
  sm:px-6

  ${{
    $defaultVariants: {
      width: 'default',
      spacing: 'default',
    },
    width: {
      narrow: `
        max-w-3xl
      `,
      default: `
        max-w-5xl
      `,
      wide: `
        max-w-6xl
      `,
    },
    spacing: {
      compact: `
        py-8
        sm:py-12
      `,
      default: `
        py-12
        sm:py-20
      `,
      hero: `
        pt-10
        pb-10
        sm:pt-16
        sm:pb-14
        md:pt-20
        md:pb-16
      `,
    },
  }}
`

//
// Component.
//

export const SectionContainer: FC<SectionContainerProps> = props => {
  const { id, width, spacing, surface, hasTopBorder, ariaLabel, children } = props

  return (
    <Section id={id} $surface={surface} $bordered={hasTopBorder} aria-label={ariaLabel}>
      <Inner $width={width} $spacing={spacing}>
        {children}
      </Inner>
    </Section>
  )
}
