import type { FC, ReactNode } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND, type AudienceId } from '../../brand'
import { useLocale } from '../../i18n'

//
// Props.
//

interface AudienceHeroProps {
  readonly audience: AudienceId
  readonly children: ReactNode
}

//
// Style.
//

const Inner = tiwi.div`
  site-frame
`

const Intro = tiwi.div`
  av-intro
`

const Label = tiwi.p`
  av-caption
`

const Title = tiwi.h1`
  av-headline
`

const Lead = tiwi.p`
  av-lead
`

const Actions = tiwi.div`
  av-actions
`

const Primary = tiwi(Link)`
  av-primary
`

const Secondary = tiwi(Link)`
  av-link
`

const Anchor = tiwi.a`
  av-link
`

const Status = tiwi.p`
  av-caption
  av-quiet
`

//
// Component.
//

export const AudienceHero: FC<AudienceHeroProps> = props => {
  const { audience, children } = props
  const { t, localize } = useLocale()
  const isSplit = audience === 'developers'
  const brand = BRAND.name
  const [start, github, end] = t('audience.status').split(/[\[\]]/)

  return (
    <Inner>
      <Intro data-split={isSplit}>
        <Label>{t(`${audience}.hero.label`, { brand })}</Label>
        <Title>{t(`${audience}.hero.title`, { brand })}</Title>
        <Lead>{t(`${audience}.hero.lead`, { brand })}</Lead>
        <Actions>
          <Primary to={localize(isSplit ? '/rfds' : '/guide')}>
            {t(isSplit ? 'audience.rfds' : 'audience.guide')}
          </Primary>
          {audience === 'windows-switchers' ? (
            <Anchor href="#your-pc">{t('audience.pc')}</Anchor>
          ) : (
            <Secondary to={localize(isSplit ? '/guide' : '/rfds')}>
              {t(isSplit ? 'audience.guide' : 'audience.rfds')}
            </Secondary>
          )}
        </Actions>
        <Status>{start}<a href={BRAND.repoUrl}>{github}</a>{end}</Status>
      </Intro>
      {children}
    </Inner>
  )
}
