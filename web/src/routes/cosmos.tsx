import type { FC } from 'react'
import { createFileRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { ProductGlyph } from '../components/product/productGlyph'
import { BrowserPreview } from '../components/product/cosmos/browserPreview'
import { CosmosLayout } from '../components/product/cosmos/cosmosLayout'
import { CosmosBookmarks } from '../components/product/cosmos/cosmosBookmarks'
import { CosmosAgents } from '../components/product/cosmos/cosmosAgents'
import { CosmosDetails } from '../components/product/cosmos/cosmosDetails'
import { CosmosDownload } from '../components/product/cosmos/cosmosDownload'
import { DEFAULT_LOCALE, translate, useTranslations } from '../i18n'
import { PRODUCTS } from '../products'

//
// Style.
//

const Hero = tiwi.section`
  cosmos-sky
  isolate
  overflow-clip
  pt-[clamp(2rem,3.4vw,3.5rem)]
  pb-[clamp(2.5rem,5vw,5rem)]
  text-center
`

const Copy = tiwi.div`
  mx-auto
  w-[92%]
`

const Icon = tiwi.img`
  mx-auto
  size-[clamp(64px,6vw,88px)]
  drop-shadow-[0_8px_14px_#3042ed30]
`

const Title = tiwi.h1`
  mt-5
  text-[clamp(42px,5.5vw,80px)]
  leading-[1.04]
  font-[660]
  tracking-[-0.048em]
  text-balance
  text-primary
`

const Lead = tiwi.p`
  mx-auto
  mt-5
  max-w-[800px]
  text-[clamp(17px,1.6vw,22px)]
  leading-[1.38]
  font-medium
  tracking-[-0.019em]
  text-balance
  text-secondary
`

const Actions = tiwi.div`
  mt-6
  flex
  flex-wrap
  items-center
  justify-center
  gap-x-4
  gap-y-1
  text-sm
  font-medium
  sm:gap-x-7
  sm:text-base
`

const Download = tiwi.a`
  product-action
  min-h-11
  px-4
  shadow-[inset_0_1px_1px_#ffffff50,0_5px_14px_#2436e324]
  sm:min-h-12
  sm:px-6
  max-sm:[&_svg]:hidden
`

const Explore = tiwi.a`
  inline-flex
  min-h-11
  items-center
  gap-1
  [color:var(--color-accent-ink)]
  underline-offset-4
  hover:underline
`

//
// Component.
//

const CosmosPage: FC = () => {
  const t = useTranslations()
  const product = BRAND.cosmos

  return (
    <>
      <Hero id="overview">
        <Copy>
          <Icon src={PRODUCTS.cosmos.icon} alt="" />
          <Title>{t('cosmos.title')}</Title>
          <Lead>{t('cosmos.lead', { product })}</Lead>
          <Actions>
            <Download href="#download">
              <ProductGlyph name="download" />
              {t('product.get', { product })}
            </Download>
            <Explore href="#layout">
              {t('cosmos.explore')}
              <ProductGlyph name="next" size={15} />
            </Explore>
          </Actions>
        </Copy>
        <BrowserPreview />
      </Hero>
      <CosmosLayout />
      <CosmosBookmarks />
      <CosmosAgents />
      <CosmosDetails />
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
      links: [{ rel: 'icon', type: 'image/svg+xml', href: PRODUCTS.cosmos.icon }],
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
