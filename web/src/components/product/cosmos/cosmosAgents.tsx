import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../../../brand'
import { useTranslations } from '../../../i18n'
import { CosmosWindow } from './cosmosWindow'

//
// Style.
//

const Chapter = tiwi.section`cx-agents`
const Container = tiwi.div`product-container`
const Heading = tiwi.h2`cx-heading`
const Lead = tiwi.p`cx-lead`
const Details = tiwi.div`cx-details`
const Caption = tiwi.p`cx-caption`
const Note = tiwi.p`cx-note`

//
// Component.
//

export const CosmosAgents: FC = () => {
  const t = useTranslations()

  return (
    <Chapter id="agents" data-tone="obsidian">
      <Container>
        <Heading>{t('cosmos.agents.title')}</Heading>
        <Lead>{t('cosmos.agents.lead')}</Lead>
        <CosmosWindow scene="agents" />
        <Details>
          <Caption>{t('cosmos.agents.caption')}</Caption>
          <Note>{t('cosmos.agents.note', { brand: BRAND.name })}</Note>
        </Details>
      </Container>
    </Chapter>
  )
}
