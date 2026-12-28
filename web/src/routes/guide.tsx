import type { FC } from 'react'
import { createFileRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { BentoCard } from '../components/bentoCard'
import { BentoGrid } from '../components/bentoGrid'
import { Eyebrow } from '../components/eyebrow'
import { SectionContainer } from '../components/sectionContainer'
import { useGuideTranslations } from '../i18n/messages/guide'

//
// Style.
//

const HeaderStack = tiwi.div`
  max-w-2xl
  space-y-4
`

const PageTitle = tiwi.h1`
  text-3xl
  leading-tight
  font-semibold
  text-primary
  sm:text-4xl
`

const PageLead = tiwi.p`
  text-base
  leading-relaxed
  text-secondary
`

const ChaptersStack = tiwi.div`
  space-y-6
`

const ChaptersHeading = tiwi.h2`
  text-xl
  font-semibold
  text-primary
`

//
// Component.
//

const GuidePage: FC = () => {
  const t = useGuideTranslations()

  return (
    <>
      <SectionContainer spacing="hero">
        <HeaderStack>
          <Eyebrow>{t('guide.eyebrow')}</Eyebrow>
          <PageTitle>{t('guide.title')}</PageTitle>
          <PageLead>{t('guide.description', { brand: BRAND.name })}</PageLead>
        </HeaderStack>
      </SectionContainer>

      <SectionContainer spacing="compact" hasTopBorder>
        <ChaptersStack>
          <ChaptersHeading>{t('guide.section.title')}</ChaptersHeading>
          <BentoGrid columns="2">
            <BentoCard
              eyebrow={t('guide.card1.eyebrow')}
              title={t('guide.card1.title')}
              description={t('guide.card1.description')}
              surface="raised"
            />
            <BentoCard
              eyebrow={t('guide.card2.eyebrow')}
              title={t('guide.card2.title')}
              description={t('guide.card2.description')}
              surface="raised"
            />
            <BentoCard
              eyebrow={t('guide.card3.eyebrow')}
              title={t('guide.card3.title')}
              description={t('guide.card3.description')}
              surface="well"
            />
            <BentoCard
              eyebrow={t('guide.card4.eyebrow')}
              title={t('guide.card4.title')}
              description={t('guide.card4.description')}
              surface="well"
            />
          </BentoGrid>
        </ChaptersStack>
      </SectionContainer>
    </>
  )
}

export const Route = createFileRoute('/guide')({
  head: () => ({
    meta: [{ title: BRAND.pageTitle('nav.guide') }],
  }),
  component: GuidePage,
})
