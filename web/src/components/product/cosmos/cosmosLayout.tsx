import { useEffect, useRef, type FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../../../brand'
import { useTranslations } from '../../../i18n'
import { BrowserTabs } from './browserTabs'
import { CosmosWindow } from './cosmosWindow'
import { Keycaps } from './keycaps'

//
// Style.
//

const Layout = tiwi.section`cx-band`
const Container = tiwi.div`product-container`
const Header = tiwi.div`cx-layout-grid`
const Title = tiwi.h2`cx-heading`
const Caption = tiwi.p`cx-caption`
const Cards = tiwi.div`
  cx-layout-grid
  cx-cards
`
const Card = tiwi.div`cx-card`
const Matrix = tiwi.div`cx-matrix`
const Cell = tiwi.div`cx-cell`
const Label = tiwi.div`cx-cell-label`
const Swipe = tiwi.div`cx-swipe`
const Profiles = tiwi.div`cx-profiles`
const Dots = tiwi.div`cx-dots`

//
// Component.
//

export const CosmosLayout: FC = () => {
  const t = useTranslations()
  const swipe = useRef<HTMLDivElement>(null)

  useEffect(() => {
    const target = swipe.current
    if (!target) {
      return
    }
    const observer = new IntersectionObserver(([entry]) => {
      if (entry.isIntersecting) {
        target.dataset.entered = 'true'
        observer.disconnect()
      }
    })
    observer.observe(target)
    return () => observer.disconnect()
  }, [])

  return (
    <Layout id="layout">
      <Container>
        <Header>
          <Title>{t('cosmos.layout.title')}</Title>
          <Caption><Keycaps text={t('cosmos.layout.lead', { product: BRAND.cosmos })} /></Caption>
        </Header>
        <Cards>
          <Card>
            <Caption>
              <strong>{t('cosmos.layout.choices')}</strong>{' '}
              <Keycaps text={t('cosmos.layout.arrangements')} />
            </Caption>
            <Matrix>
              {(['left', 'top'] as const).map(position =>
                (['bar', 'palette'] as const).map(command => (
                  <Cell key={position + command}>
                    <Label>{t(`demo.${position}.${command}`)}</Label>
                    <CosmosWindow scene="matrix" position={position} command={command} />
                  </Cell>
                )),
              )}
            </Matrix>
          </Card>
          <Card>
            <Swipe ref={swipe} aria-hidden="true">
              <Profiles>
                <BrowserTabs scene="swipe" profile="work" page="planning" />
                <BrowserTabs scene="swipe" profile="personal" page="kettle" />
              </Profiles>
              <Dots><span /><span /><span /></Dots>
            </Swipe>
            <Caption>
              <strong>{t('cosmos.layout.swipe')}</strong>{' '}
              {t('cosmos.layout.profiles')}
            </Caption>
          </Card>
        </Cards>
      </Container>
    </Layout>
  )
}
