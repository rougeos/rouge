import type { FC } from 'react'
import { Link, createFileRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { BentoCard } from '../components/bentoCard'
import { BentoGrid } from '../components/bentoGrid'
import { CosmosLayoutPreview } from '../components/cosmosLayoutPreview'
import { Eyebrow } from '../components/eyebrow'
import { FeatureGroup, FeatureGroupItem } from '../components/featureGroup'
import { ProductDownloadCard } from '../components/productDownloadCard'
import { SectionContainer } from '../components/sectionContainer'
import { DEFAULT_LOCALE, translate, useLocale } from '../i18n'
import { COSMOS_PRODUCT } from '../products'

//
// Style.
//

const HeroBackdrop = tiwi.div`
  bg-product-hero
`

const HeroStack = tiwi.div`
  max-w-3xl
  space-y-6
`

const HeroTitle = tiwi.h1`
  text-3xl
  leading-tight
  font-semibold
  text-primary
  sm:text-5xl
  sm:leading-tight
`

const HeroLead = tiwi.p`
  max-w-2xl
  text-base
  leading-relaxed
  text-secondary
  sm:text-xl
  sm:leading-relaxed
`

const Actions = tiwi.div`
  flex
  flex-col
  gap-3
  pt-1
  sm:flex-row
  sm:flex-wrap
  sm:items-center
`

const PrimaryAnchorCta = tiwi.a`
  inline-flex
  min-h-11
  items-center
  justify-center
  rounded-lg
  bg-accent
  px-4
  py-2.5
  text-sm
  font-medium
  text-on-accent
  transition-colors
  motion-reduce:transition-none
  hover:bg-accent-hover
  active:bg-accent-active
  sm:min-h-10

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const SecondaryAnchorCta = tiwi.a`
  inline-flex
  min-h-11
  items-center
  justify-center
  rounded-lg
  border
  border-line-1
  bg-surface-2
  px-4
  py-2.5
  text-sm
  font-medium
  text-primary
  transition-colors
  motion-reduce:transition-none
  hover:bg-fill-2
  sm:min-h-10

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const FamilyTextLink = tiwi(Link)`
  inline-flex
  min-h-11
  items-center
  justify-center
  rounded-lg
  px-3
  py-2.5
  text-sm
  font-medium
  text-accent-ink
  transition-colors
  motion-reduce:transition-none
  hover:bg-accent-tint
  sm:min-h-10

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const SectionStack = tiwi.div`
  space-y-8
`

const SectionIntro = tiwi.div`
  max-w-2xl
  space-y-2.5
`

const SectionTitle = tiwi.h2`
  text-2xl
  leading-tight
  font-semibold
  text-primary
  sm:text-3xl
`

const SectionDescription = tiwi.p`
  text-sm
  leading-relaxed
  text-secondary
  sm:text-base
`

//
// Component.
//

const CosmosPage: FC = () => {
  const { t, localize } = useLocale()

  return (
    <>
      <HeroBackdrop>
        <SectionContainer id="overview" spacing="hero" surface="transparent">
          <HeroStack>
            <Eyebrow hasAccentDot>
              {t('product.cosmos.hero.eyebrow', { brand: BRAND.name })}
            </Eyebrow>
            <HeroTitle>{t('product.cosmos.hero.title')}</HeroTitle>
            <HeroLead>{t('product.cosmos.hero.lead')}</HeroLead>
            <Actions>
              <PrimaryAnchorCta href="#download">
                {t('product.cosmos.hero.ctaDownload')}
              </PrimaryAnchorCta>
              <SecondaryAnchorCta href="#layouts">
                {t('product.cosmos.hero.ctaLayouts')}
              </SecondaryAnchorCta>
              <FamilyTextLink to={localize('/')}>
                {t('product.cosmos.hero.ctaOs', { brand: BRAND.name })}
              </FamilyTextLink>
            </Actions>
          </HeroStack>
        </SectionContainer>
      </HeroBackdrop>

      <SectionContainer id="layouts" spacing="default" hasTopBorder>
        <SectionStack>
          <SectionIntro>
            <Eyebrow hasAccentDot>{t('product.cosmos.layouts.eyebrow')}</Eyebrow>
            <SectionTitle>{t('product.cosmos.layouts.title')}</SectionTitle>
            <SectionDescription>{t('product.cosmos.layouts.description')}</SectionDescription>
          </SectionIntro>

          <CosmosLayoutPreview />
        </SectionStack>
      </SectionContainer>

      <SectionContainer id="features" spacing="default" hasTopBorder>
        <SectionStack>
          <SectionIntro>
            <Eyebrow>{t('product.cosmos.highlights.eyebrow')}</Eyebrow>
            <SectionTitle>{t('product.cosmos.highlights.title')}</SectionTitle>
          </SectionIntro>

          <BentoGrid columns="3">
            <BentoCard
              eyebrow={t('product.cosmos.highlights.card1.eyebrow')}
              title={t('product.cosmos.highlights.card1.title')}
              description={t('product.cosmos.highlights.card1.description')}
              surface="raised"
              span="2"
            />
            <BentoCard
              eyebrow={t('product.cosmos.highlights.card2.eyebrow')}
              title={t('product.cosmos.highlights.card2.title')}
              description={t('product.cosmos.highlights.card2.description')}
              surface="well"
            />
            <BentoCard
              eyebrow={t('product.cosmos.highlights.card3.eyebrow')}
              title={t('product.cosmos.highlights.card3.title')}
              description={t('product.cosmos.highlights.card3.description')}
              surface="well"
            />
            <BentoCard
              eyebrow={t('product.cosmos.highlights.card4.eyebrow')}
              title={t('product.cosmos.highlights.card4.title')}
              description={t('product.cosmos.highlights.card4.description')}
              surface="raised"
              span="2"
            />
          </BentoGrid>
        </SectionStack>
      </SectionContainer>

      <SectionContainer spacing="compact">
        <FeatureGroup
          title={t('product.cosmos.features.title')}
          description={t('product.cosmos.features.description')}
          columns="3"
          hasTopBorder
        >
          <FeatureGroupItem
            title={t('product.cosmos.features.item1.title')}
            meta={t('product.cosmos.features.item1.meta')}
            description={t('product.cosmos.features.item1.description')}
          />
          <FeatureGroupItem
            title={t('product.cosmos.features.item2.title')}
            meta={t('product.cosmos.features.item2.meta')}
            description={t('product.cosmos.features.item2.description')}
          />
          <FeatureGroupItem
            title={t('product.cosmos.features.item3.title')}
            meta={t('product.cosmos.features.item3.meta')}
            description={t('product.cosmos.features.item3.description')}
          />
          <FeatureGroupItem
            title={t('product.cosmos.features.item4.title')}
            meta={t('product.cosmos.features.item4.meta')}
            description={t('product.cosmos.features.item4.description')}
          />
          <FeatureGroupItem
            title={t('product.cosmos.features.item5.title')}
            meta={t('product.cosmos.features.item5.meta')}
            description={t('product.cosmos.features.item5.description')}
          />
          <FeatureGroupItem
            title={t('product.cosmos.features.item6.title')}
            meta={t('product.cosmos.features.item6.meta')}
            description={t('product.cosmos.features.item6.description', { brand: BRAND.name })}
          />
        </FeatureGroup>
      </SectionContainer>

      <SectionContainer id="download" spacing="default" surface="subtle" hasTopBorder>
        <ProductDownloadCard product={COSMOS_PRODUCT} />
      </SectionContainer>
    </>
  )
}

export const Route = createFileRoute('/cosmos')({
  head: () => {
    const title = BRAND.pageTitle('product.cosmos.name')
    const description = translate(DEFAULT_LOCALE, 'product.cosmos.metaDescription', {
      brand: BRAND.name,
    })

    return {
      meta: [
        { title },
        { name: 'description', content: description },
        { property: 'og:title', content: title },
        { property: 'og:description', content: description },
        { property: 'og:type', content: 'website' },
      ],
    }
  },
  component: CosmosPage,
})
