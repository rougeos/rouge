import type { FC, ReactNode } from 'react'
import tiwi from 'tiwi'

//
// Props.
//

interface CosmosSectionProps {
  readonly id: string
  readonly title: string
  readonly introduction: string
  readonly isTinted?: boolean
  readonly children: ReactNode
}

//
// Style.
//

const Band = tiwi.section`
  py-[clamp(3.5rem,6.5vw,6.5rem)]
  ${{
    tinted: `bg-(--gallery)`,
  }}
`

const Content = tiwi.div`
  product-width
`

const Heading = tiwi.h2`
  product-display
`

const Intro = tiwi.p`
  mt-4
  mb-[clamp(2rem,3vw,3.25rem)]
  max-w-[850px]
  text-[clamp(17px,1.6vw,22px)]
  leading-[1.42]
  font-medium
  tracking-[-0.018em]
  text-pretty
  text-secondary
`

//
// Component.
//

export const CosmosSection: FC<CosmosSectionProps> = props => {
  const { id, title, introduction, isTinted, children } = props
  return (
    <Band id={id} aria-labelledby={`${id}-title`} $tinted={isTinted}>
      <Content>
        <Heading id={`${id}-title`}>{title}</Heading>
        <Intro>{introduction}</Intro>
        {children}
      </Content>
    </Band>
  )
}
