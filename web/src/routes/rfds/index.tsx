import type { FC } from 'react'
import { useEffect, useMemo, useState } from 'react'
import { createFileRoute, useNavigate } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { Button } from '../../components/button'
import { Eyebrow } from '../../components/eyebrow'
import { RfdCategorySelect } from '../../components/rfdCategorySelect'
import { RfdFeaturedCard } from '../../components/rfdFeaturedCard'
import { RfdRow } from '../../components/rfdRow'
import { RfdSearchInput } from '../../components/rfdSearchInput'
import { RfdStatusFilter } from '../../components/rfdStatusFilter'
import { SectionContainer } from '../../components/sectionContainer'
import { DEFAULT_LOCALE, translate, useTranslations } from '../../i18n'
import {
  RFD_CATEGORIES,
  RFD_COUNTS,
  RFD_FEATURED,
  RFD_INDEX,
  RFD_RAW_TOTAL,
  filterRfds,
  getCategoryCounts,
} from '../../lib/rfds'
import type { RfdStatusFilterValue } from '../../lib/rfds'

//
// Types.
//

interface RfdsSearchParams {
  readonly q?: string
  readonly status?: RfdStatusFilterValue
  readonly category?: string
}

//
// Constants.
//

const STATUS_FILTER_VALUES = new Set<string>(['decided', 'refined', 'superseded', 'reversed'])

//
// Style.
//

const HeroLayout = tiwi.div`
  flex
  flex-col
  gap-6
  md:flex-row
  md:items-end
  md:justify-between
`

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

const StatsBar = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-x-4
  gap-y-2
  pt-1
`

const StatItem = tiwi.span`
  inline-flex
  items-center
  gap-1.5
  font-mono
  text-code-xs
  tabular-nums
  text-secondary
`

const StatDot = tiwi.span`
  h-1.5
  w-1.5
  shrink-0
  rounded-full

  ${{
    tone: {
      accent: `
        bg-accent
      `,
      positive: `
        bg-positive
      `,
      warning: `
        bg-warning
      `,
      muted: `
        bg-fill-5
      `,
    },
  }}
`

const RepoLink = tiwi.a`
  inline-flex
  min-h-11
  shrink-0
  items-center
  justify-center
  self-start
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
  md:self-end

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const FeaturedStack = tiwi.div`
  space-y-6
`

const SectionHeader = tiwi.div`
  max-w-2xl
  space-y-2
`

const SectionTitle = tiwi.h2`
  text-xl
  font-semibold
  text-primary
  sm:text-2xl
`

const SectionLead = tiwi.p`
  text-sm
  leading-relaxed
  text-secondary
`

const FeaturedGrid = tiwi.div`
  grid
  grid-cols-1
  gap-4
  md:grid-cols-2
`

const ArchiveStack = tiwi.div`
  space-y-5
`

const ControlsCard = tiwi.div`
  space-y-3
  rounded-2xl
  border
  border-line-0
  bg-surface-2
  p-3.5
  sm:p-4
`

const FilterRow = tiwi.div`
  flex
  flex-col
  gap-3
  lg:flex-row
  lg:items-center
  lg:justify-between
`

const ResultsBar = tiwi.div`
  flex
  flex-wrap
  items-center
  justify-between
  gap-2
  px-0.5
`

const ResultsCount = tiwi.p`
  font-mono
  text-code-xs
  tabular-nums
  text-secondary-solid
`

const ListContainer = tiwi.ul`
  overflow-hidden
  rounded-2xl
  border
  border-line-0
  bg-surface-1
`

const EmptyCard = tiwi.div`
  flex
  flex-col
  items-center
  gap-3
  rounded-2xl
  border
  border-line-0
  bg-surface-2
  px-6
  py-12
  text-center
`

const EmptyTitle = tiwi.h3`
  text-base
  font-semibold
  text-primary
`

const EmptyDescription = tiwi.p`
  max-w-md
  text-sm
  text-secondary
`

const RawLogNotice = tiwi.div`
  flex
  flex-col
  gap-4
  rounded-2xl
  border
  border-line-0
  bg-surface-2
  p-5
  sm:flex-row
  sm:items-center
  sm:justify-between
  sm:p-6
`

const RawLogCopy = tiwi.div`
  max-w-xl
  space-y-1
`

const RawLogTitle = tiwi.h2`
  text-sm
  font-semibold
  text-primary
`

const RawLogDescription = tiwi.p`
  text-sm
  leading-relaxed
  text-secondary
`

const RawLogLink = tiwi.a`
  inline-flex
  min-h-10
  shrink-0
  items-center
  justify-center
  self-start
  rounded-lg
  border
  border-line-1
  bg-surface-1
  px-3.5
  py-2
  text-xs
  font-medium
  text-primary
  transition-colors
  hover:bg-fill-1
  sm:min-h-0
  sm:self-center

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

//
// Component.
//

function validateSearch(search: Record<string, unknown>): RfdsSearchParams {
  const rawQuery = typeof search.q === 'string' ? search.q : undefined
  const rawStatus = typeof search.status === 'string' ? search.status : undefined
  const rawCategory = typeof search.category === 'string' ? search.category : undefined

  const q = rawQuery !== undefined && rawQuery.length > 0 ? rawQuery : undefined
  const status =
    rawStatus !== undefined && STATUS_FILTER_VALUES.has(rawStatus)
      ? (rawStatus as RfdStatusFilterValue)
      : undefined
  const category =
    rawCategory !== undefined && rawCategory.trim().length > 0 ? rawCategory.trim() : undefined

  return { q, status, category }
}

const RfdsIndexPage: FC = () => {
  const t = useTranslations()
  const search = Route.useSearch()
  const navigate = useNavigate({ from: Route.fullPath })

  const [query, setQuery] = useState<string>(search.q ?? '')

  useEffect(() => {
    setQuery(search.q ?? '')
  }, [search.q])

  const categoryCounts = useMemo(() => getCategoryCounts(RFD_INDEX), [])
  const activeStatus: RfdStatusFilterValue = search.status ?? 'all'
  const activeCategory =
    search.category !== undefined && RFD_CATEGORIES.includes(search.category)
      ? search.category
      : ''

  const hasActiveFilters =
    query.trim().length > 0 || activeStatus !== 'all' || activeCategory.length > 0

  const filteredRfds = useMemo(
    () =>
      filterRfds(RFD_INDEX, {
        query,
        status: activeStatus,
        category: activeCategory,
      }),
    [query, activeStatus, activeCategory],
  )

  const updateSearch = (next: {
    readonly q?: string
    readonly status?: RfdStatusFilterValue
    readonly category?: string
  }): void => {
    const nextQ = next.q !== undefined ? next.q : query
    const nextStatus = next.status !== undefined ? next.status : activeStatus
    const nextCategory = next.category !== undefined ? next.category : activeCategory

    void navigate({
      search: {
        q: nextQ.trim().length > 0 ? nextQ : undefined,
        status: nextStatus !== 'all' ? nextStatus : undefined,
        category: nextCategory.length > 0 ? nextCategory : undefined,
      },
      replace: true,
    })
  }

  const handleQueryChange = (nextValue: string): void => {
    setQuery(nextValue)
    updateSearch({ q: nextValue })
  }

  const handleStatusChange = (nextStatus: RfdStatusFilterValue): void => {
    updateSearch({ status: nextStatus })
  }

  const handleCategoryChange = (nextCategory: string): void => {
    updateSearch({ category: nextCategory })
  }

  const handleReset = (): void => {
    setQuery('')
    void navigate({
      search: {},
      replace: true,
    })
  }

  const showFeaturedSection = !hasActiveFilters && RFD_FEATURED.length > 0

  return (
    <>
      <SectionContainer spacing="hero">
        <HeroLayout>
          <HeaderStack>
            <Eyebrow>{t('rfds.eyebrow')}</Eyebrow>
            <PageTitle>{t('rfds.title')}</PageTitle>
            <PageLead>{t('rfds.description', { brand: BRAND.name })}</PageLead>

            <StatsBar>
              <StatItem>
                <StatDot $tone="accent" aria-hidden="true" />
                <span>{t('rfds.stats.total', { count: RFD_COUNTS.total })}</span>
              </StatItem>
              {RFD_COUNTS.decided > 0 ? (
                <StatItem>
                  <StatDot $tone="positive" aria-hidden="true" />
                  <span>{t('rfds.stats.decided', { count: RFD_COUNTS.decided })}</span>
                </StatItem>
              ) : undefined}
              {RFD_COUNTS.refined > 0 ? (
                <StatItem>
                  <StatDot $tone="warning" aria-hidden="true" />
                  <span>{t('rfds.stats.refined', { count: RFD_COUNTS.refined })}</span>
                </StatItem>
              ) : undefined}
              {RFD_COUNTS.superseded > 0 ? (
                <StatItem>
                  <StatDot $tone="muted" aria-hidden="true" />
                  <span>{t('rfds.stats.superseded', { count: RFD_COUNTS.superseded })}</span>
                </StatItem>
              ) : undefined}
            </StatsBar>
          </HeaderStack>

          <RepoLink href={`${BRAND.repoUrl}/tree/main/decisions`} target="_blank" rel="noreferrer">
            {t('rfds.cta.repo')}
          </RepoLink>
        </HeroLayout>
      </SectionContainer>

      {showFeaturedSection ? (
        <SectionContainer spacing="compact" hasTopBorder>
          <FeaturedStack>
            <SectionHeader>
              <Eyebrow>{t('rfds.featured.eyebrow')}</Eyebrow>
              <SectionTitle>{t('rfds.featured.title')}</SectionTitle>
              <SectionLead>{t('rfds.featured.description')}</SectionLead>
            </SectionHeader>

            <FeaturedGrid>
              {RFD_FEATURED.map(rfd => (
                <RfdFeaturedCard key={rfd.id} rfd={rfd} />
              ))}
            </FeaturedGrid>
          </FeaturedStack>
        </SectionContainer>
      ) : undefined}

      <SectionContainer spacing="compact" hasTopBorder>
        <ArchiveStack>
          <SectionHeader>
            <SectionTitle>{t('rfds.catalog.title')}</SectionTitle>
          </SectionHeader>

          <ControlsCard>
            <RfdSearchInput value={query} onChange={handleQueryChange} />

            <FilterRow>
              <RfdStatusFilter
                value={activeStatus}
                counts={RFD_COUNTS}
                onChange={handleStatusChange}
              />

              <RfdCategorySelect
                value={activeCategory}
                categories={RFD_CATEGORIES}
                categoryCounts={categoryCounts}
                totalCount={RFD_COUNTS.total}
                onChange={handleCategoryChange}
              />
            </FilterRow>
          </ControlsCard>

          <ResultsBar>
            <ResultsCount>
              {t('rfds.filter.resultsCount', {
                shown: filteredRfds.length,
                total: RFD_COUNTS.total,
              })}
            </ResultsCount>

            {hasActiveFilters ? (
              <Button intent="ghost" size="small" onClick={handleReset}>
                {t('rfds.filter.reset')}
              </Button>
            ) : undefined}
          </ResultsBar>

          {filteredRfds.length > 0 ? (
            <ListContainer>
              {filteredRfds.map(rfd => (
                <RfdRow key={rfd.id} rfd={rfd} />
              ))}
            </ListContainer>
          ) : (
            <EmptyCard role="status">
              <EmptyTitle>{t('rfds.empty.title')}</EmptyTitle>
              <EmptyDescription>{t('rfds.empty.description')}</EmptyDescription>
              <Button intent="secondary" size="small" onClick={handleReset}>
                {t('rfds.filter.reset')}
              </Button>
            </EmptyCard>
          )}

          <RawLogNotice>
            <RawLogCopy>
              <RawLogTitle>{t('rfds.rawLog.title')}</RawLogTitle>
              <RawLogDescription>
                {t('rfds.rawLog.note', {
                  published: RFD_COUNTS.total,
                  rawTotal: RFD_RAW_TOTAL,
                })}
              </RawLogDescription>
            </RawLogCopy>
            <RawLogLink
              href={`${BRAND.repoUrl}/tree/main/decisions`}
              target="_blank"
              rel="noreferrer"
            >
              {t('rfds.rawLog.cta', { rawTotal: RFD_RAW_TOTAL })}
            </RawLogLink>
          </RawLogNotice>
        </ArchiveStack>
      </SectionContainer>
    </>
  )
}

export const Route = createFileRoute('/rfds/')({
  validateSearch,
  head: () => {
    const title = BRAND.pageTitle('nav.rfds')
    const description = translate(DEFAULT_LOCALE, 'rfds.description', { brand: BRAND.name })
    return {
      meta: [
        { title },
        { name: 'description', content: description },
        { property: 'og:title', content: title },
        { property: 'og:description', content: description },
      ],
    }
  },
  component: RfdsIndexPage,
})
