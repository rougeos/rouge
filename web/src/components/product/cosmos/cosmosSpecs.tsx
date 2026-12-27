import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../../../brand'
import { useTranslations } from '../../../i18n'
import { Keycaps } from './keycaps'

//
// Constants.
//

const SPECS = ['gpu', 'display', 'engine', 'extensions', 'sync', 'license'] as const

//
// Style.
//

const Chapter = tiwi.section`cx-specs`
const Container = tiwi.div`product-container`
const Header = tiwi.div`cx-specs-header`
const Title = tiwi.h2`cx-heading`
const Lead = tiwi.p`cx-lead`
const Grid = tiwi.dl`cx-grid`
const Cell = tiwi.div`cx-spec`

//
// Component.
//

export const CosmosSpecs: FC = () => {
  const t = useTranslations()

  return (
    <Chapter id="specs">
      <Container>
        <Header>
          <Title>{t('cosmos.specs.title')}</Title>
          <Lead>{t('cosmos.specs.lead', { product: BRAND.cosmos })}</Lead>
        </Header>
        <Grid>
          {SPECS.map(spec => (
            <Cell key={spec}>
              <dt><Keycaps text={t(`cosmos.${spec}`)} /></dt>
              <dd>{t(`cosmos.${spec}.body`)}</dd>
            </Cell>
          ))}
        </Grid>
      </Container>
    </Chapter>
  )
}
