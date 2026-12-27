import type { FC } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { AUDIENCES, BRAND, type AudienceId } from '../../brand'
import { useLocale } from '../../i18n'

//
// Constants.
//

const DOORS = {
  developers: ['/rfds', BRAND.repoUrl, '/guide'],
  'apple-fans': ['/guide', '/rfds', BRAND.repoUrl],
  'windows-switchers': ['/guide', BRAND.helpPath, BRAND.repoUrl],
}

//
// Props.
//

interface AudienceClosingProps {
  readonly audience: AudienceId
}

//
// Style.
//

const Band = tiwi.section`
  av-band
  av-closing
`

const Inner = tiwi.div`
  site-frame
`

const Title = tiwi.h2`
  av-title
`

const Lead = tiwi.p`
  av-lead
`

const Doors = tiwi.div`
  av-doors
`

const Door = tiwi(Link)`
  av-door
`

const Heading = tiwi.strong`
  av-door-title
`

const Detail = tiwi.span`
  av-body
`

const Quiet = tiwi.p`
  av-caption
  av-quiet
`

//
// Component.
//

export const AudienceClosing: FC<AudienceClosingProps> = props => {
  const { audience } = props
  const { t, localize } = useLocale()
  const others = AUDIENCES.filter(item => item.id !== audience)
  const quiet = t(`${audience}.quiet`, { brand: BRAND.name })

  return (
    <Band aria-labelledby="closing">
      <Inner>
        <Title id="closing">{t(`${audience}.closing`)}</Title>
        <Lead>{t(`${audience}.line`)}</Lead>
        <Doors>
          {([0, 1, 2] as const).map(index => {
            const href = DOORS[audience][index]
            const isExternal = href === BRAND.repoUrl
            return (
              <Door key={href} to={isExternal ? href : localize(href)}>
                <Heading>{t(`${audience}.door${index}`)} <span aria-hidden="true">{isExternal ? '↗' : '›'}</span></Heading>
                <Detail>{t(`${audience}.door${index}.body`)}</Detail>
              </Door>
            )
          })}
        </Doors>
        <Quiet>
          {quiet.split(/[\[\]]/).map((part, index) => index % 2 ? (
            <Link key={index} to={localize(others[(index - 1) / 2].href)}>{part}</Link>
          ) : part)}
        </Quiet>
      </Inner>
    </Band>
  )
}
