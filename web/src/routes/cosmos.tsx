import type { FC } from 'react'
import { createFileRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { ProductGlyph } from '../components/product/productGlyph'
import { LayoutControls } from '../components/product/cosmos/layoutControls'
import { CosmosLayout } from '../components/product/cosmos/cosmosLayout'
import { CosmosBookmarks } from '../components/product/cosmos/cosmosBookmarks'
import { CosmosAgents } from '../components/product/cosmos/cosmosAgents'
import { CosmosSpecs } from '../components/product/cosmos/cosmosSpecs'
import { CosmosDownload } from '../components/product/cosmos/cosmosDownload'
import { DEFAULT_LOCALE, translate, useTranslations } from '../i18n'
import { PRODUCTS } from '../products'
import cosmosCss from '../styles/cosmos.css?url'

//
// Style.
//

const Hero = tiwi.section`cx-hero`
const Container = tiwi.div`product-container`
const Title = tiwi.h1`cx-title`
const Lead = tiwi.p`cx-lead`
const Actions = tiwi.div`cx-actions`
const Primary = tiwi.a`cx-primary`
const Explore = tiwi.a`cx-link`
const Status = tiwi.p`cx-note`

//
// Component.
//

const CosmosPage: FC = () => {
  const t = useTranslations()
  const product = BRAND.cosmos

  return (
    <>
      <Hero id="overview">
        <Container>
          <img src={PRODUCTS.cosmos.icon} width={72} height={72} alt="" />
          <Title>{t('cosmos.title')}</Title>
          <Lead>{t('cosmos.lead', { product })}</Lead>
          <Actions>
            <Primary href="#get" data-product-cta>{t('product.get', { product })}</Primary>
            <Explore href="#layout">
              {t('cosmos.explore')}
              <ProductGlyph name="next" size={12} />
            </Explore>
          </Actions>
          <Status>{t('product.status')}</Status>
          <LayoutControls />
        </Container>
      </Hero>
      <CosmosLayout />
      <CosmosBookmarks />
      <CosmosAgents />
      <CosmosSpecs />
      <CosmosDownload />
    </>
  )
}

export const Route = createFileRoute('/cosmos')({
  head: () => {
    const product = BRAND.cosmos
    const title = translate(DEFAULT_LOCALE, 'meta.pageTitle', { section: product, brand: BRAND.name })
    const description = translate(DEFAULT_LOCALE, 'cosmos.lead', { product })
    return {
      links: [
        { rel: 'stylesheet', href: cosmosCss },
        { rel: 'icon', type: 'image/svg+xml', href: PRODUCTS.cosmos.icon },
      ],
      meta: [
        { title },
        { name: 'description', content: description },
        { property: 'og:title', content: title },
        { property: 'og:description', content: description },
      ],
    }
  },
  component: CosmosPage,
})
