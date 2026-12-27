import { useEffect, useState, type FC } from 'react'
import { Radio } from '@base-ui/react/radio'
import { RadioGroup } from '@base-ui/react/radio-group'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useLocale } from '../../i18n'
import { ProductShot } from '../productShot'
import { CaretText } from '../scene/caretText'
import { MenuBar } from '../scene/menuBar'

//
// Style.
//

const Section = tiwi.section`
  hv-hero
`

const Inner = tiwi.div`
  site-frame
`

const Eyebrow = tiwi.p`
  hv-eyebrow
`

const Headline = tiwi.h1`
  hv-headline
`

const Unbroken = tiwi.span`
  whitespace-nowrap
`

const Lead = tiwi.p`
  hv-lead
`

const Actions = tiwi.div`
  hv-actions
`

const Primary = tiwi(Link)`
  hv-primary
`

const Secondary = tiwi(Link)`
  hv-link
`

const Status = tiwi.p`
  hv-eyebrow
  hv-status
`

const Stage = tiwi.div`
  hv-stage
  hv-resume
`

const Files = tiwi.div`
  hv-files
`

const Letter = tiwi.div`
  hv-window
  hv-letter
`

const Title = tiwi.div`
  hv-titlebar
`

const Recipient = tiwi.div`
  hv-recipient
`

const Body = tiwi.p`
  hv-draft
`

const Days = tiwi(RadioGroup)`
  hv-days
`

const Day = tiwi(Radio.Root)`
  hv-day
`

const Shade = tiwi.div`
  hv-sleep
`

//
// Component.
//

export const Hero: FC = () => {
  const { t, localize } = useLocale()
  const headline = t('home.hero.title')
  const split = headline.lastIndexOf(' ') + 1
  const [day, setDay] = useState('friday')
  const [clock, setClock] = useState('friday')
  const [isAsleep, setIsAsleep] = useState(false)

  useEffect(() => {
    if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
      return
    }
    const timer = window.setTimeout(() => setDay('monday'), 1800)
    const cancel = () => window.clearTimeout(timer)
    const events = ['keydown', 'pointerdown', 'wheel', 'touchstart']
    events.forEach(event => window.addEventListener(event, cancel, { once: true, passive: true }))
    return () => {
      cancel()
      events.forEach(event => window.removeEventListener(event, cancel))
    }
  }, [])

  useEffect(() => {
    if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
      setClock(day)
      return
    }
    if (day === clock) {
      setIsAsleep(false)
      return
    }
    setIsAsleep(true)
    const timer = window.setTimeout(() => setClock(day), 240)
    return () => window.clearTimeout(timer)
  }, [day, clock])

  return (
    <Section data-header-tone="auto" aria-labelledby="home-title">
      <Inner>
        <Eyebrow>{t('home.hero.eyebrow', { brand: BRAND.name })}</Eyebrow>
        <Headline id="home-title">{headline.slice(0, split)}<Unbroken>{headline.slice(split)}</Unbroken></Headline>
        <Lead>{t('home.hero.lead', { brand: BRAND.name })}</Lead>
        <Actions>
          <Primary to={localize('/guide')}>{t('home.hero.guide')}</Primary>
          <Secondary to={localize('/rfds')}>{t('home.hero.decisions')}</Secondary>
        </Actions>
        <Status>{t('home.hero.status')}</Status>
        <Stage>
          <MenuBar app={t('home.hero.mail')} clock={t(clock === 'friday' ? 'home.hero.friClock' : 'home.hero.monClock')} />
          <Files>
            <ProductShot shotId="files" alt={t('home.hero.files')} isFramed={false} />
          </Files>
          <Letter role="group" aria-label={t('home.hero.letter')}>
            <Title>{t('home.hero.draft')}</Title>
            <Recipient><span>{t('home.hero.to')}</span>{t('home.hero.name')}</Recipient>
            <Body><CaretText text={t('home.hero.body')} /></Body>
          </Letter>
          <Days value={day} aria-label={t('home.hero.time')} onValueChange={value => setDay(String(value))}>
            <Day value="friday">{t('home.hero.friday')}</Day>
            <Day value="monday">{t('home.hero.monday')}</Day>
          </Days>
          <Shade aria-hidden="true" data-asleep={isAsleep} />
        </Stage>
      </Inner>
    </Section>
  )
}
