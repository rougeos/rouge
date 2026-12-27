import type { FC } from 'react'
import { Tabs } from '@base-ui/react/tabs'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../../brand'
import { useLocale } from '../../../i18n'
import { ProductShot } from '../../productShot'
import { ProductGlyph } from '../productGlyph'
import { Keycaps } from './keycaps'

//
// Constants.
//

const PLATFORMS = ['os', 'mac', 'windows'] as const

//
// Style.
//

const Download = tiwi.section`
  cx-band
  cx-get
`
const Container = tiwi.div`product-container`
const Heading = tiwi.h2`cx-heading`
const Platforms = tiwi(Tabs.Root)`cx-platforms`
const Options = tiwi(Tabs.List)`cx-segments`
const Option = tiwi(Tabs.Tab)`cx-segment`
const Description = tiwi(Tabs.Panel)`cx-lead`
const Actions = tiwi.div`cx-actions`
const Builds = tiwi.a`cx-primary`
const Source = tiwi.a`cx-link`
const Status = tiwi.p`cx-note`
const Family = tiwi.section`cx-family`
const Title = tiwi.h3`cx-subhead`
const Caption = tiwi.p`cx-caption`
const Visit = tiwi(Link)`cx-link`
const Capture = tiwi.div`cx-files`

//
// Component.
//

export const CosmosDownload: FC = () => {
  const { t, localize } = useLocale()
  const product = BRAND.cosmos
  const brand = BRAND.name

  return (
    <>
      <Download id="get">
        <Container>
          <Heading>{t('cosmos.get.title')}</Heading>
          <Platforms defaultValue="os">
            <Options aria-label={t('product.platform')} activateOnFocus>
              {PLATFORMS.map(platform => (
                <Option key={platform} value={platform}>
                  {t(`product.${platform}`, { brand })}
                </Option>
              ))}
            </Options>
            {PLATFORMS.map(platform => (
              <Description key={platform} value={platform} keepMounted>
                <Keycaps text={t(`cosmos.get.${platform}`, { product })} />
              </Description>
            ))}
          </Platforms>
          <Actions>
            <Builds href={`${BRAND.repoUrl}/releases`}>{t('product.builds')}</Builds>
            <Source href={BRAND.repoUrl}>
              {t('product.source')}
              <ProductGlyph name="next" size={12} />
            </Source>
          </Actions>
          <Status>{t('cosmos.get.status', { product })}</Status>
        </Container>
      </Download>
      <Family id="family">
        <Container>
          <div>
            <Title>{t('cosmos.family.title')}</Title>
            <Caption>{t('cosmos.family.body', { product, brand })}</Caption>
            <Visit to={localize('/')}>
              {t('product.visit', { brand })}
              <ProductGlyph name="next" size={12} />
            </Visit>
          </div>
          <Capture>
            <ProductShot shotId="files" alt={t('product.files', { brand })} isFramed={false} />
          </Capture>
        </Container>
      </Family>
    </>
  )
}
