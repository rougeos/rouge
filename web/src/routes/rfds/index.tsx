import { useEffect, useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import { createFileRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { RfdFilterSelect } from '../../components/rfdFilterSelect'
import { RfdRow } from '../../components/rfdRow'
import { RfdSearchInput } from '../../components/rfdSearchInput'
import { SiteArrow } from '../../components/siteArrow'
import { DEFAULT_LOCALE, translate, useTranslations } from '../../i18n'
import {
  RFD_CATEGORIES,
  RFD_COUNTS,
  RFD_INDEX,
  filterRfds,
  formatRfdArea,
  getRepoFileUrl,
  type RfdStatusFilterValue,
} from '../../lib/rfds'

//
// Types.
//

interface RfdsSearchParams {
  readonly q?: string
  readonly view?: 'core' | 'all'
  readonly status?: RfdStatusFilterValue
  readonly category?: string
}

//
// Constants.
//

const STATUSES = ['decided', 'refined', 'superseded', 'reversed'] as const

//
// Style.
//

const Archive = tiwi.div`
  site-frame
  pb-14
  md:pb-20
`

const Masthead = tiwi.header`
  grid
  items-end
  gap-5
  pt-10
  pb-7
  sm:pt-16
  sm:pb-10
  lg:grid-cols-[1fr_auto]
  lg:pt-20
  lg:pb-12
`

const PageTitle = tiwi.h1`
  text-[clamp(2rem,5.1vw,3.75rem)]
  leading-[1.06]
  font-semibold
  tracking-[-0.057em]
  text-balance
  text-primary
`

const Lead = tiwi.p`
  mt-4
  text-base
  leading-[1.55]
  tracking-[-0.012em]
  text-pretty
  text-secondary
  sm:text-[17px]
`

const Meta = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-x-4
  gap-y-1
  text-xs
  text-secondary
  lg:pb-1
`

const Source = tiwi.a`
  site-focus
  inline-flex
  items-center
  gap-1
  font-medium
  text-primary
  hover:underline
  underline-offset-4
  decoration-accent
`

const FilterBar = tiwi.div`
  border-y
  border-line-1
  md:flex
  md:min-h-16
  md:items-center
  md:justify-between
  md:gap-4
`

const Filters = tiwi.div`
  flex
  flex-wrap
  items-center
  justify-between
  gap-x-2
  md:self-stretch
  md:gap-x-7
  lg:gap-x-10
`

const Views = tiwi.div`
  flex
  items-stretch
  gap-3
  self-stretch
  sm:gap-6
`

const ViewButton = tiwi(Button)`
  site-focus
  relative
  min-h-11
  text-xs
  font-medium
  text-secondary
  hover:text-primary
  aria-pressed:text-primary
  aria-pressed:after:absolute
  aria-pressed:after:inset-x-0
  aria-pressed:after:-bottom-px
  aria-pressed:after:h-0.5
  aria-pressed:after:bg-accent
`

const Selects = tiwi.div`
  flex
  items-center
  gap-2.5
  sm:gap-5
  md:border-s
  md:border-line-1
  md:ps-6
  lg:gap-7
`

const Columns = tiwi.div`
  hidden
  border-b
  border-line-0
  py-3.5
  text-[12px]
  font-medium
  text-secondary
  md:rfd-columns
`

const DateLabel = tiwi.span`
  text-end
`

const Reset = tiwi(Button)`
  site-focus
  font-medium
  text-primary
  underline
  decoration-accent
  underline-offset-4
`

const Empty = tiwi.div`
  space-y-3
  border-b
  border-line-0
  py-16
  text-center
  text-sm
  text-secondary
`

const EmptyTitle = tiwi.h2`
  text-lg
  font-semibold
  tracking-tight
  text-primary
`

const ArchiveNote = tiwi.p`
  mt-8
  flex
  flex-wrap
  items-center
  gap-x-2
  gap-y-1
  text-xs
  leading-relaxed
  text-secondary
`

//
// Component.
//

function validateSearch(search: Record<string, unknown>): RfdsSearchParams {
  return {
    q: typeof search.q === 'string' || typeof search.q === 'number' ? String(search.q) : undefined,
    view: search.view === 'core' ? 'core' : undefined,
    status: STATUSES.find(value => value === search.status),
    category: typeof search.category === 'string' ? search.category : undefined,
  }
}

const RfdsIndexPage: FC = () => {
  const t = useTranslations()
  const search = Route.useSearch()
  const navigate = Route.useNavigate()
  const [query, setQuery] = useState(search.q ?? '')
  const isCore = search.view === 'core'
  const source = getRepoFileUrl('decisions/')
  const category = RFD_CATEGORIES.find(value => value === search.category) ?? ''
  const status = search.status ?? 'all'
  const hasFilters = isCore || category.length > 0 || status !== 'all' || query.trim().length > 0
  const results = filterRfds(RFD_INDEX, { query, isCore, status, category })

  useEffect(() => {
    setQuery(search.q ?? '')
  }, [search.q])

  const areas = RFD_CATEGORIES.map(value => ({ value, label: formatRfdArea(value) }))
  const statuses = STATUSES
    .filter(value => value === status || RFD_COUNTS[value] > 0)
    .map(value => ({ value, label: t(`rfds.status.${value}`) }))

  const update = (next: RfdsSearchParams) => {
    const { q = query, view = search.view, status: nextStatus = status, category: nextArea = category } = next
    void navigate({
      search: {
        q: q || undefined,
        view: view === 'core' ? view : undefined,
        status: nextStatus === 'all' ? undefined : nextStatus,
        category: nextArea || undefined,
      },
      replace: true,
      resetScroll: false,
    })
  }

  const reset = () => {
    setQuery('')
    void navigate({ search: {}, replace: true, resetScroll: false })
  }

  return (
    <Archive>
      <Masthead>
        <div>
          <PageTitle>{t('rfds.title')}</PageTitle>
          <Lead>{t('rfds.description', { brand: BRAND.name })}</Lead>
        </div>
        <Meta>
          <span role="status">
            {hasFilters
              ? t('rfds.filter.resultsCount', { shown: results.length, total: RFD_COUNTS.total })
              : t('rfds.count', { count: RFD_COUNTS.total })}
          </span>
          {hasFilters && results.length > 0 ? <Reset onClick={reset}>{t('rfds.filter.reset')}</Reset> : undefined}
          <Source href={source} target="_blank" rel="noreferrer">
            {t('rfds.cta.repo')} <SiteArrow direction="external" />
          </Source>
        </Meta>
      </Masthead>

      <FilterBar>
        <RfdSearchInput
          value={query}
          onChange={q => {
            setQuery(q)
            update({ q })
          }}
        />
        <Filters>
          <Views role="group" aria-label={t('rfds.filter.view')}>
            <ViewButton aria-pressed={!isCore} onClick={() => update({ view: 'all' })}>
              {t('rfds.filter.all')}
            </ViewButton>
            <ViewButton aria-pressed={isCore} onClick={() => update({ view: 'core' })}>
              {t('rfds.filter.core')}
            </ViewButton>
          </Views>
          <Selects>
            <RfdFilterSelect
              label={t('rfds.detail.category')}
              value={category}
              options={[{ value: '', label: t('rfds.filter.allCategories') }, ...areas]}
              onChange={value => update({ category: value })}
            />
            <RfdFilterSelect
              label={t('rfds.detail.status')}
              value={status}
              options={[{ value: 'all', label: t('rfds.status.all') }, ...statuses]}
              onChange={value => update({ status: STATUSES.find(item => item === value) ?? 'all' })}
            />
          </Selects>
        </Filters>
      </FilterBar>

      {results.length ? (
        <>
          <Columns aria-hidden="true">
            <span>{t('rfds.number')}</span>
            <span>{t('rfds.decision')}</span>
            <span>{t('rfds.detail.category')}</span>
            <span>{t('rfds.detail.status')}</span>
            <DateLabel>{t('rfds.detail.date')}</DateLabel>
          </Columns>
          <ul>
            {results.map(rfd => <RfdRow key={rfd.id} rfd={rfd} />)}
          </ul>
        </>
      ) : (
        <Empty>
          <EmptyTitle>{t('rfds.empty.title')}</EmptyTitle>
          <p>{t('rfds.empty.description')}</p>
          <Reset onClick={reset}>{t('rfds.filter.reset')}</Reset>
        </Empty>
      )}

      <ArchiveNote>
        {t('rfds.archive')}
        <Source href={source} target="_blank" rel="noreferrer">
          {t('rfds.archive.link')} <SiteArrow direction="external" />
        </Source>
      </ArchiveNote>
    </Archive>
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
