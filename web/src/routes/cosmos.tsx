import type { FC } from 'react'
import { Link, createFileRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { BrowserPreview } from '../components/product/cosmos/browserPreview'
import { CosmosHighlights } from '../components/product/cosmos/cosmosHighlights'
import { CosmosFeatures } from '../components/product/cosmos/cosmosFeatures'
import { CosmosDetails } from '../components/product/cosmos/cosmosDetails'
import { CosmosDownload } from '../components/product/cosmos/cosmosDownload'
import { ProductGlyph } from '../components/product/productGlyph'
import { DEFAULT_LOCALE, translate, useLocale } from '../i18n'

//
// Style.
//

const Studio = tiwi.section`
  cosmos-studio
  isolate
  overflow-hidden
  px-[4%]
  pt-8
  pb-12
  text-center
  sm:pt-10
  sm:pb-16
`

const Lockup = tiwi.div`
  flex
  items-center
  justify-center
  gap-3
  text-[26px]
  font-semibold
  tracking-[-0.04em]
  sm:text-[32px]
`

const Mark = tiwi.img`
  size-14
  drop-shadow-[0_6px_9px_#233ae833]
  sm:size-16
`

const Headline = tiwi.h1`
  product-display
  mt-3
  text-[clamp(3.5rem,7vw,5.25rem)]
  text-[light-dark(#0a1026,#fafaff)]
`

const Lead = tiwi.p`
  mx-auto
  mt-3
  max-w-3xl
  text-[clamp(1.05rem,1.8vw,1.35rem)]
  leading-snug
  font-medium
  tracking-tight
  text-balance
  text-[light-dark(#47516a,#bbc2dc)]
`

const Actions = tiwi.div`
  mt-5
  flex
  flex-wrap
  items-center
  justify-center
  gap-x-6
  gap-y-2
`

const Download = tiwi.a`
  product-action
  min-h-12
  px-5
  text-sm
  shadow-[0_4px_12px_#2639ca33,inset_0_1px_1px_#ffffff55]
  sm:px-6
  sm:text-base
`

const Included = tiwi(Link)`
  inline-flex
  min-h-11
  items-center
  gap-1
  text-sm
  font-medium
  text-accent-ink
  underline-offset-4
  hover:underline
  sm:text-base
`

//
// Component.
//

const CosmosPage: FC = () => {
  const { t, localize } = useLocale()

  return (
    <>
      <Studio id="overview">
        <Lockup>
          <Mark src="/cosmos/orbit.svg" alt="" />
          {BRAND.cosmos}
        </Lockup>
        <Headline>{t('cosmos.title')}</Headline>
        <Lead>{t('cosmos.lead', { brand: BRAND.name })}</Lead>
        <Actions>
          <Download href="#download">
            <ProductGlyph name="download" />
            {t('product.download')}
          </Download>
          <Included to={localize('/')}>
            {t('product.included', { brand: BRAND.name })}
            <ProductGlyph name="next" size={14} />
          </Included>
        </Actions>
        <BrowserPreview />
      </Studio>
      <CosmosHighlights />
      <CosmosFeatures />
      <CosmosDetails />
      <CosmosDownload />
    </>
  )
}

export const Route = createFileRoute('/cosmos')({
  head: () => {
    const title = translate(DEFAULT_LOCALE, 'meta.pageTitle', { section: BRAND.cosmos, brand: BRAND.name })
    const description = translate(DEFAULT_LOCALE, 'cosmos.lead', { brand: BRAND.name })
    return {
      links: [{ rel: 'icon', type: 'image/svg+xml', href: '/cosmos/orbit.svg' }],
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
