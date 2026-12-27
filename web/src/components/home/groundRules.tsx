import { useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useTranslations } from '../../i18n'
import { MomentScene } from './momentScene'

//
// Constants.
//

const MOMENTS = ['film', 'call', 'drive', 'recipes'] as const

//
// Style.
//

const Section = tiwi.section`
  hv-chapter
  hv-rules
`

const Inner = tiwi.div`
  site-frame
`

const Intro = tiwi.div`
  hv-split
  hv-rules-intro
`

const Heading = tiwi.h2`
  hv-heading
`

const Eyebrow = tiwi.p`
  hv-eyebrow
`

const Lead = tiwi.p`
  hv-lead
`

const Rail = tiwi.div`
  hv-split
  hv-rail
`

const Moment = tiwi.article`
  hv-moment
`

const Row = tiwi.div`
  hv-row
`

const Title = tiwi.h3`
  hv-title
`

const Trigger = tiwi(Button)`
  hv-trigger
`

const Index = tiwi.span`
  hv-index
`

const Story = tiwi.div`
  hv-story
`

const Body = tiwi.p`
  hv-body
`

const Rule = tiwi.p`
  hv-rule
`

const Scene = tiwi.div`
  hv-stage
  hv-scene
`

const Closing = tiwi.p`
  hv-fifth
`

//
// Component.
//

export const GroundRules: FC = () => {
  const t = useTranslations()
  const [active, setActive] = useState(0)

  return (
    <Section data-header-tone="auto" aria-labelledby="rules-title">
      <Inner>
        <Intro>
          <div>
            <Eyebrow>{t('home.rules.eyebrow')}</Eyebrow>
            <Heading id="rules-title">{t('home.rules.title')}</Heading>
          </div>
          <Lead>{t('home.rules.lead', { brand: BRAND.name })}</Lead>
        </Intro>
        <Rail>
          <Eyebrow>{t('home.rules.prompt')}</Eyebrow>
          {MOMENTS.map((moment, index) => {
            const isOpen = active === index
            return (
              <Moment key={moment} data-open={isOpen}>
                <Row>
                  <Title>
                    <Trigger
                      type="button"
                      aria-expanded={isOpen}
                      aria-controls={`story-${moment} scene-${moment}`}
                      onClick={event => {
                        const trigger = event.currentTarget
                        setActive(index)
                        if (!isOpen && window.matchMedia('(width < 768px)').matches) {
                          // Collapsing an earlier story can move the new one above the viewport.
                          requestAnimationFrame(() => trigger.scrollIntoView({ block: 'start' }))
                        }
                      }}
                    >
                      <Index aria-hidden="true">{String(index + 1).padStart(2, '0')}</Index>
                      {t(`home.${moment}.title`)}
                    </Trigger>
                  </Title>
                  <Story id={`story-${moment}`} hidden={!isOpen}>
                    <Body>{t(`home.${moment}.body`, { brand: BRAND.name })}</Body>
                    <Rule>{t(`home.${moment}.label`)} <strong>{t(`home.${moment}.rule`)}</strong></Rule>
                  </Story>
                </Row>
                <Scene id={`scene-${moment}`} inert={!isOpen}>
                  <MomentScene key={String(isOpen)} moment={moment} />
                </Scene>
              </Moment>
            )
          })}
          <Closing>{t('home.rules.closing', { brand: BRAND.name })}</Closing>
        </Rail>
      </Inner>
    </Section>
  )
}
