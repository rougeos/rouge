import type { FC } from 'react'
import { Link, createFileRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { BentoCard } from '../components/bentoCard'
import { BentoGrid } from '../components/bentoGrid'
import { Eyebrow } from '../components/eyebrow'
import { FeatureGroup, FeatureGroupItem } from '../components/featureGroup'
import { SectionContainer } from '../components/sectionContainer'
import { useLocale } from '../i18n'
import { useHomeTranslations } from '../i18n/messages/home'

//
// Style.
//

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

const HeroTagline = tiwi.p`
  max-w-2xl
  text-base
  leading-relaxed
  text-secondary
  sm:text-xl
  sm:leading-relaxed
`

const HeroDescription = tiwi.p`
  max-w-2xl
  text-sm
  leading-relaxed
  text-secondary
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

const PrimaryActionLink = tiwi(Link)`
  inline-flex
  min-h-11
  items-center
  justify-center
  rounded-lg
  bg-inverse
  px-4
  py-2.5
  text-sm
  font-medium
  text-on-inverse
  transition-opacity
  hover:opacity-85
  sm:min-h-0

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const SecondaryActionLink = tiwi(Link)`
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
  hover:bg-fill-2
  sm:min-h-0

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const ExternalActionLink = tiwi.a`
  inline-flex
  min-h-11
  items-center
  justify-center
  rounded-lg
  px-3
  py-2.5
  text-sm
  font-medium
  text-secondary
  transition-colors
  hover:bg-fill-1
  hover:text-primary
  sm:min-h-0

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const SectionStack = tiwi.div`
  space-y-8
`

const SectionIntro = tiwi.div`
  max-w-2xl
  space-y-2
`

const SectionTitle = tiwi.h2`
  text-2xl
  leading-tight
  font-semibold
  text-primary
  sm:text-3xl
`

//
// Component.
//

const HomePage: FC = () => {
  const { t: shared, localize } = useLocale()
  const t = useHomeTranslations()

  return (
    <>
      <SectionContainer spacing="hero">
        <HeroStack>
          <Eyebrow hasAccentDot>{shared('brand.statusLabel')}</Eyebrow>
          <HeroTitle>{BRAND.name}</HeroTitle>
          <HeroTagline>{shared('brand.tagline')}</HeroTagline>
          <HeroDescription>{shared('brand.description')}</HeroDescription>
          <Actions>
            <PrimaryActionLink to={localize('/guide')}>{t('home.cta.guide')}</PrimaryActionLink>
            <SecondaryActionLink to={localize('/rfds')}>{t('home.cta.rfds')}</SecondaryActionLink>
            <ExternalActionLink href={BRAND.repoUrl} target="_blank" rel="noreferrer">
              {t('home.cta.github')}
            </ExternalActionLink>
          </Actions>
        </HeroStack>
      </SectionContainer>

      <SectionContainer spacing="compact" hasTopBorder>
        <SectionStack>
          <SectionIntro>
            <Eyebrow>{t('home.highlights.eyebrow')}</Eyebrow>
            <SectionTitle>{t('home.highlights.title')}</SectionTitle>
          </SectionIntro>

          <BentoGrid columns="3">
            <BentoCard
              eyebrow={t('home.highlights.card1.eyebrow')}
              title={t('home.highlights.card1.title')}
              description={t('home.highlights.card1.description')}
              surface="raised"
            />
            <BentoCard
              eyebrow={t('home.highlights.card2.eyebrow')}
              title={t('home.highlights.card2.title')}
              description={t('home.highlights.card2.description')}
              surface="well"
            />
            <BentoCard
              eyebrow={t('home.highlights.card3.eyebrow')}
              title={t('home.highlights.card3.title')}
              description={t('home.highlights.card3.description')}
              surface="raised"
            />
          </BentoGrid>
        </SectionStack>
      </SectionContainer>

      <SectionContainer spacing="compact">
        <FeatureGroup
          title={t('home.principles.title')}
          description={t('home.principles.description')}
          columns="3"
          hasTopBorder
        >
          <FeatureGroupItem
            title={t('home.principles.item1.title')}
            meta={t('home.principles.item1.meta')}
            description={t('home.principles.item1.description')}
          />
          <FeatureGroupItem
            title={t('home.principles.item2.title')}
            meta={t('home.principles.item2.meta')}
            description={t('home.principles.item2.description')}
          />
          <FeatureGroupItem
            title={t('home.principles.item3.title')}
            meta={t('home.principles.item3.meta')}
            description={t('home.principles.item3.description')}
          />
        </FeatureGroup>
      </SectionContainer>
    </>
  )
}

export const Route = createFileRoute('/')({
  component: HomePage,
})
