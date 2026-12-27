import type { FC, ReactNode } from 'react'
import tiwi from 'tiwi'

//
// Props.
//

interface HomeSectionProps {
  readonly title: string
  readonly introduction?: string
  readonly isTinted?: boolean
  readonly children: ReactNode
}

//
// Style.
//

const Band = tiwi.section`
  overflow-clip
  py-[clamp(4rem,8vw,7.5rem)]

  ${{
    tinted: `bg-[light-dark(#f6f6f8,#1c1c1e)]`,
  }}
`

const Column = tiwi.div`
  mx-auto
  w-[88%]
  max-w-[1168px]
`

const Heading = tiwi.h2`
  text-[clamp(36px,4.7vw,64px)]
  font-semibold
  leading-[1.06]
  tracking-[-0.045em]
  text-balance
  text-primary
`

const Introduction = tiwi.p`
  mt-5
  max-w-[790px]
  text-[clamp(18px,1.7vw,24px)]
  font-medium
  leading-[1.38]
  tracking-[-0.018em]
  text-pretty
  text-secondary
`

const Stage = tiwi.div`
  mt-[clamp(2rem,4vw,3.75rem)]
`

//
// Component.
//

export const HomeSection: FC<HomeSectionProps> = props => {
  const { title, introduction, isTinted, children } = props
  return (
    <Band $tinted={isTinted} aria-label={title}>
      <Column>
        <Heading>{title}</Heading>
        {introduction && <Introduction>{introduction}</Introduction>}
        <Stage>{children}</Stage>
      </Column>
    </Band>
  )
}
