import type { FC, ReactNode } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { useLocale } from '../../i18n'
import type { MessageKey } from '../../i18n'
import { AudienceIcon } from './audienceIcon'

//
// Props.
//

interface AudienceFeatureProps {
  readonly title: MessageKey
  readonly body: MessageKey
  readonly isWide?: boolean
  readonly links?: readonly {
    readonly href: string
    readonly label: MessageKey
  }[]
  readonly children: ReactNode
}

//
// Style.
//

const Feature = tiwi.section`
  min-w-0
  md:col-span-5
  ${{
    wide: `md:col-span-7`,
  }}
`

const Stage = tiwi.div`
  relative
  isolate
  grid
  min-h-[300px]
  place-items-center
  overflow-hidden
  rounded-[28px]
  bg-surface-3
  [container-type:inline-size]
  sm:min-h-[360px]
  lg:min-h-[410px]
`

const Caption = tiwi.div`
  mt-6
  max-w-[58ch]
  pe-3
  ps-1
`

const Heading = tiwi.h3`
  mb-2
  text-balance
  text-[clamp(24px,2.45vw,32px)]
  leading-[1.14]
  font-[640]
  tracking-[-0.04em]
`

const Description = tiwi.p`
  text-[17px]
  leading-[1.55]
  tracking-[-0.012em]
  text-secondary
`

const Links = tiwi.div`
  mt-2
  flex
  flex-wrap
  gap-x-5
`

const Read = tiwi(Link)`
  inline-flex
  min-h-11
  items-center
  gap-1
  rounded-sm
  text-sm
  font-medium
  text-primary
  underline-offset-4
  decoration-accent
  decoration-2
  hover:underline
  focus-visible:outline-2
`

//
// Component.
//

export const AudienceFeature: FC<AudienceFeatureProps> = props => {
  const { title, body, isWide, links, children } = props
  const { t, localize } = useLocale()

  return (
    <Feature $wide={isWide}>
      <Stage>{children}</Stage>
      <Caption>
        <Heading>{t(title)}</Heading>
        <Description>{t(body)}</Description>
        {links && (
          <Links>
            {links.map(link => (
              <Read key={link.href} to={localize(link.href)}>
                {t(link.label)} <AudienceIcon name="arrow" size={16} />
              </Read>
            ))}
          </Links>
        )}
      </Caption>
    </Feature>
  )
}
