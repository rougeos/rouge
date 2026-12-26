import type { FC } from 'react'
import { useEffect, useMemo, useState } from 'react'
import { createFileRoute, useNavigate } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { Button } from '../../components/button'
import { RfdMasthead } from '../../components/rfdMasthead'
import { RfdCategorySelect } from '../../components/rfdCategorySelect'
import { RfdFeaturedCard } from '../../components/rfdFeaturedCard'
import { RfdRow } from '../../components/rfdRow'
import { RfdSearchInput } from '../../components/rfdSearchInput'
import { RfdStatusFilter } from '../../components/rfdStatusFilter'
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
// Props.
//

//
// Style.
//

const Journal = tiwi.div`
  rfd-journal
`

const Shelf = tiwi.section`
  rfd-frame
  pt-10
  sm:pt-14
`

const SectionHeader = tiwi.div`
  flex
  items-center
  justify-between
  gap-4
  mb-6
`

const SectionTitle = tiwi.h2`
  text-[28px]
  shrink-0
  font-semibold
  leading-tight
  tracking-[-0.045em]
  sm:text-[36px]
`

const JumpLink = tiwi.a`
  rfd-focus
  rfd-action
  flex
  items-center
  min-h-11
  gap-2
  text-sm
  font-medium
`

const Leads = tiwi.div`
  grid
  gap-5
  md:grid-cols-3
  md:gap-y-0
`

const MoreReadings = tiwi.div`
  rfd-readings
  mt-5
  grid
  sm:grid-cols-2
  lg:grid-cols-5
  lg:mt-9
`

const Archive = tiwi.section`
  rfd-frame
  scroll-mt-16
  py-10
  md:py-16
`

const Controls = tiwi.div`
  grid
  gap-3
  mb-6
  sm:grid-cols-2
  sm:[&>:first-child]:col-span-2
  lg:grid-cols-[minmax(0,1fr)_auto_15rem]
  lg:[&>:first-child]:col-span-1
`

const ResultInfo = tiwi.div`
  flex
  items-center
  flex-wrap
  justify-end
  gap-x-3
  gap-y-1
  max-sm:min-h-14
  max-sm:flex-col
  max-sm:items-end
  max-sm:justify-center
`

const ResultsCount = tiwi.p`
  rfd-muted
  font-mono
  text-code-xs
  tabular-nums
`

const Columns = tiwi.div`
  rfd-columns
  rfd-label
  rfd-muted
  hidden
  py-3
  border-t
  border-line-1
  md:grid
`

const DateLabel = tiwi.span`
  text-end
`

const List = tiwi.ul`
  border-y
  border-line-2
`

const EmptyState = tiwi.div`
  space-y-4
  py-16
  border-y
  border-line-1
  text-center
`

const EmptyTitle = tiwi.h3`
  text-lg
  font-semibold
`

const EmptyDescription = tiwi.p`
  rfd-muted
  text-sm
`

const RepoLink = tiwi.a`
  rfd-focus
  rfd-action
  inline-flex
  items-center
  gap-2
  mt-6
  min-h-11
  text-sm
  font-medium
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
      resetScroll: false,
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
      resetScroll: false,
    })
  }

  const shouldShowShelf = RFD_FEATURED.length > 0

  return (
    <Journal>
      <RfdMasthead />
      {shouldShowShelf ? (
        <Shelf aria-labelledby="foundations">
          <SectionHeader>
            <SectionTitle id="foundations">{t('rfds.featured.title')}</SectionTitle>
            <JumpLink href="#decisions">
              {t('rfds.catalog.jump')}
              <span aria-hidden="true">↓</span>
            </JumpLink>
          </SectionHeader>
          <Leads>
            {RFD_FEATURED.slice(0, 3).map(rfd => (
              <RfdFeaturedCard key={rfd.id} rfd={rfd} isLead />
            ))}
          </Leads>
          <MoreReadings>
            {RFD_FEATURED.slice(3).map(rfd => (
              <RfdFeaturedCard key={rfd.id} rfd={rfd} isLead={false} />
            ))}
          </MoreReadings>
        </Shelf>
      ) : undefined}

      <Archive id="decisions" aria-labelledby="archive-heading">
        <SectionHeader>
          <SectionTitle id="archive-heading">{t('rfds.catalog.title')}</SectionTitle>
          <ResultInfo>
            <ResultsCount role="status">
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
          </ResultInfo>
        </SectionHeader>

        <Controls>
          <RfdSearchInput value={query} onChange={handleQueryChange} />
          <RfdStatusFilter value={activeStatus} counts={RFD_COUNTS} onChange={handleStatusChange} />
          <RfdCategorySelect
            value={activeCategory}
            categories={RFD_CATEGORIES}
            categoryCounts={categoryCounts}
            totalCount={RFD_COUNTS.total}
            onChange={handleCategoryChange}
          />
        </Controls>

        {filteredRfds.length > 0 ? (
          <>
            <Columns aria-hidden="true">
              <span>{t('rfds.catalog.id')}</span>
              <span>{t('rfds.catalog.decision')}</span>
              <span>{t('rfds.detail.status')}</span>
              <span>{t('rfds.detail.category')}</span>
              <DateLabel>{t('rfds.detail.date')}</DateLabel>
            </Columns>
            <List>
              {filteredRfds.map(rfd => (
                <RfdRow key={rfd.id} rfd={rfd} />
              ))}
            </List>
          </>
        ) : (
          <EmptyState>
            <EmptyTitle>{t('rfds.empty.title')}</EmptyTitle>
            <EmptyDescription>{t('rfds.empty.description')}</EmptyDescription>
          </EmptyState>
        )}

        <RepoLink href={`${BRAND.repoUrl}/tree/main/decisions`} target="_blank" rel="noreferrer">
          {t('rfds.rawLog.cta', { rawTotal: RFD_RAW_TOTAL })}
          <span aria-hidden="true">↗</span>
        </RepoLink>
      </Archive>
    </Journal>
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
