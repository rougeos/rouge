import type { FC } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useLocale } from '../../i18n'
import { SiteArrow } from '../siteArrow'
import { CaretText } from '../scene/caretText'

//
// Constants.
//

const DOORS = [
  { name: 'guide', path: '/guide' },
  { name: 'rfds', path: '/rfds' },
  { name: 'help', path: BRAND.helpPath },
] as const

//
// Style.
//

const Section = tiwi.section`
  hv-chapter
  hv-closing
`

const Inner = tiwi.div`
  site-frame
`

const Intro = tiwi.div`
  hv-intro
`

const Eyebrow = tiwi.p`
  hv-eyebrow
`

const Heading = tiwi.h2`
  hv-heading
`

const Lead = tiwi.p`
  hv-lead
`

const Strip = tiwi.div`
  hv-doors
`

const Door = tiwi(Link)`
  hv-door
`

const External = tiwi.a`
  hv-door
`

const Title = tiwi.h3`
  hv-title
`

const Copy = tiwi.p`
  hv-body
`

const SignOff = tiwi.p`
  hv-sign-off
`

//
// Component.
//

export const Closing: FC = () => {
  const { t, localize } = useLocale()

  return (
    <Section data-header-tone="auto" aria-labelledby="closing-title">
      <Inner>
        <Intro>
          <Eyebrow>{t('home.closing.eyebrow')}</Eyebrow>
          <Heading id="closing-title">{t('home.closing.title')}</Heading>
          <Lead>{t('home.closing.lead', { brand: BRAND.name })}</Lead>
        </Intro>
        <Strip>
          {DOORS.map(({ name, path }) => (
            <Door key={name} to={localize(path)}>
              <Title>{t(`home.closing.${name}`)}</Title>
              <Copy>{t(`home.closing.${name}Body`)}</Copy>
            </Door>
          ))}
          <External href={BRAND.repoUrl} target="_blank" rel="noreferrer">
            <Title>{t('nav.github')}<SiteArrow direction="external" /></Title>
            <Copy>{t('home.closing.githubBody')}</Copy>
          </External>
        </Strip>
        <SignOff><CaretText text={t('home.closing.signOff')} /></SignOff>
      </Inner>
    </Section>
  )
}
