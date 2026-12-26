import type { FC } from 'react'
import { createFileRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { Eyebrow } from '../components/eyebrow'
import { FeatureGroup, FeatureGroupItem } from '../components/featureGroup'
import { SectionContainer } from '../components/sectionContainer'
import { useTranslations } from '../i18n'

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

const ActionRow = tiwi.div`
  pt-2
`

const RepoLink = tiwi.a`
  inline-flex
  min-h-11
  items-center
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

//
// Component.
//

const RfdsPage: FC = () => {
  const t = useTranslations()

  return (
    <>
      <SectionContainer spacing="hero">
        <HeaderStack>
          <Eyebrow>{t('rfds.eyebrow')}</Eyebrow>
          <PageTitle>{t('rfds.title')}</PageTitle>
          <PageLead>{t('rfds.description', { brand: BRAND.name })}</PageLead>
          <ActionRow>
            <RepoLink href={`${BRAND.repoUrl}/tree/main/decisions`} target="_blank" rel="noreferrer">
              {t('rfds.cta.repo')}
            </RepoLink>
          </ActionRow>
        </HeaderStack>
      </SectionContainer>

      <SectionContainer spacing="compact" hasTopBorder>
        <FeatureGroup
          title={t('rfds.group.title')}
          description={t('rfds.group.description')}
          columns="3"
        >
          <FeatureGroupItem
            title={t('rfds.item1.title')}
            meta={t('rfds.item1.meta')}
            description={t('rfds.item1.description')}
          />
          <FeatureGroupItem
            title={t('rfds.item2.title')}
            meta={t('rfds.item2.meta')}
            description={t('rfds.item2.description')}
          />
          <FeatureGroupItem
            title={t('rfds.item3.title')}
            meta={t('rfds.item3.meta')}
            description={t('rfds.item3.description')}
          />
        </FeatureGroup>
      </SectionContainer>
    </>
  )
}

export const Route = createFileRoute('/rfds')({
  head: () => ({
    meta: [{ title: BRAND.pageTitle('nav.rfds') }],
  }),
  component: RfdsPage,
})
