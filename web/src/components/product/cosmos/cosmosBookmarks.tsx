import type { FC } from 'react'
import { Tabs } from '@base-ui/react/tabs'
import tiwi from 'tiwi'
import { BRAND } from '../../../brand'
import { useTranslations } from '../../../i18n'
import { CosmosWindow } from './cosmosWindow'

//
// Constants.
//

const STEPS = ['save', 'wander', 'return'] as const

//
// Style.
//

const Chapter = tiwi.section`cx-bookmarks`
const Container = tiwi.div`product-container`
const Heading = tiwi.h2`cx-heading`
const Lead = tiwi.p`cx-lead`
const Story = tiwi(Tabs.Root)`cx-story`
const Rail = tiwi(Tabs.List)`cx-rail`
const Step = tiwi(Tabs.Tab)`cx-step`
const Number = tiwi.span`cx-mono`
const Title = tiwi.span`cx-step-title`
const Stage = tiwi(Tabs.Panel)`cx-stage`

//
// Component.
//

export const CosmosBookmarks: FC = () => {
  const t = useTranslations()
  const product = BRAND.cosmos

  return (
    <Chapter id="bookmarks">
      <Container>
        <Heading>{t('cosmos.bookmarks.title')}</Heading>
        <Lead>{t('cosmos.bookmarks.lead', { product })}</Lead>
        <Story defaultValue="save" orientation="vertical">
          <Rail aria-label={t('cosmos.bookmarks')} activateOnFocus>
            {STEPS.map((step, index) => (
              <Step key={step} value={step} aria-label={t(`cosmos.${step}`)} aria-describedby={`step-${step}`}>
                <Number aria-hidden="true">{String(index + 1).padStart(2, '0')}</Number>
                <Title>{t(`cosmos.${step}`)}</Title>
                <span id={`step-${step}`}>{t(`cosmos.${step}.body`, { product })}</span>
              </Step>
            ))}
          </Rail>
          {STEPS.map(step => (
            <Stage key={step} value={step}>
              <CosmosWindow scene={step} />
            </Stage>
          ))}
        </Story>
      </Container>
    </Chapter>
  )
}
