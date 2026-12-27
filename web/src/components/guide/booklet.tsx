import type { FC } from 'react'
import { useCallback, useEffect } from 'react'
import { Button } from '@base-ui/react/button'
import { getRouteApi } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { useLocale } from '../../i18n'
import { CHAPTERS, LAST_PAGE, chapterFor } from './chapters'
import { ChapterMenu } from './chapterMenu'
import { GuideCover } from './guideCover'
import { GuidePage } from './guidePage'

//
// Constants.
//

const route = getRouteApi('/guide')

//
// Style.
//

const Desk = tiwi.div`
  guide-desk
  flex
  flex-col
  items-center
  justify-center
  pt-2
  min-[60rem]:pb-[clamp(1rem,calc(20svh-9rem),2rem)]
  [&_button]:cursor-pointer
  [&_button:disabled]:cursor-default
  [&_button:focus-visible]:outline-2
  [&_button:focus-visible]:outline-focus-ring
`

const Reader = tiwi.div`
  w-(--page-width)
  ${{
    open: `min-[60rem]:w-[calc(2*var(--page-width))]`,
  }}
`

const Utility = tiwi.div`
  mb-2
  flex
  min-h-11
  items-center
  justify-between
  gap-2
  text-xs
  text-secondary
  min-[60rem]:mb-4
`

const SpreadLabel = tiwi.span`
  hidden
  min-[60rem]:inline
`

const PageLabel = tiwi.span`
  min-[60rem]:hidden
`

const Shortcuts = tiwi.div`
  hidden
  items-center
  text-primary
  min-[60rem]:flex
`

const Contents = tiwi(Button)`
  me-2
  flex
  h-11
  items-center
  gap-2
  font-medium
  hover:underline
  underline-offset-4
`

const Chevron = tiwi.span`
  size-[.6em]
  -rotate-45
  border-e-[1.5px]
  border-b-[1.5px]
  rtl:rotate-[135deg]
  ${{
    previous: `
      rotate-[135deg]
      rtl:-rotate-45
    `,
  }}
`

const Turn = tiwi(Button)`
  flex
  h-11
  w-9
  items-center
  justify-center
  disabled:opacity-30
  enabled:hover:bg-fill-1
  ${{
    margin: `
      absolute
      top-1/2
      hidden
      h-20
      w-11
      -translate-y-1/2
      text-[32px]
      text-secondary
      hover:text-primary
      enabled:min-[60rem]:flex
    `,
    side: {
      start: `-start-[88px]`,
      end: `-end-[88px]`,
    },
    mobile: `
      w-auto
      gap-3
      px-3
      text-sm
      font-medium
    `,
  }}
`

const MobileControls = tiwi.nav`
  sticky
  bottom-0
  z-10
  mt-3
  flex
  w-full
  items-center
  justify-between
  bg-[light-dark(#e9e7e2,#0a0a0b)]
  px-4
  py-2
  min-[60rem]:hidden
`

const Book = tiwi.div`
  guide-book
  relative
  isolate
  flex
`

const Tabs = tiwi.nav`
  pointer-events-none
  absolute
  inset-x-0
  inset-y-[5%]
  hidden
  grid-rows-7
  gap-1
  min-[60rem]:grid
`

const Tab = tiwi(Button)`
  guide-tab
  pointer-events-auto
  relative
  start-[calc(100%+4px)]
  flex
  w-8
  items-center
  justify-center
  text-[11.5px]
  font-medium
  text-primary
  ${{
    turned: `
      -start-9
      rotate-180
    `,
  }}
`

const TabLabel = tiwi.span`
  flex
  items-center
  gap-1.5
  whitespace-nowrap
  [writing-mode:vertical-rl]
`

const Edge = tiwi.div`
  guide-edge
  ${{
    side: {
      start: `-start-[5px]`,
      end: `-end-[5px]`,
    },
  }}
`

const Spine = tiwi.div`
  guide-crease
  pointer-events-none
  absolute
  inset-y-0
  start-[45%]
  hidden
  w-[10%]
  min-[60rem]:block
`

const Leaf = tiwi.div`
  guide-turn
  w-full
  min-w-0
  [container-type:inline-size]
  ${{
    other: `
      hidden
      min-[60rem]:block
    `,
    side: {
      start: `
        origin-right
        [--angle:7deg]
      `,
      end: `
        origin-left
        [--angle:-7deg]
      `,
    },
  }}
`

const Heading = tiwi.h1`
  sr-only
`

//
// Component.
//

export const Booklet: FC = () => {
  const { page = 1 } = route.useSearch()
  const navigate = route.useNavigate()
  const { dir, t } = useLocale()
  const isCover = page === 1
  // Keep the requested page in the URL even when its facing page is also visible.
  const first = page - page % 2
  const chapter = chapterFor(page)
  const title = chapter === undefined
    ? t('guide.front')
    : first === 6 ? t('guide.around') : t(`guide.${chapter.id}.title`)
  const previous = Math.max(1, first - 2)
  const next = first + 2

  const turnTo = useCallback((target: number) => {
    if (target < 1 || target > LAST_PAGE || page === target) {
      return
    }
    void navigate({ search: target === 1 ? {} : { page: target } })
  }, [navigate, page])

  useEffect(() => {
    const handleKey = (event: KeyboardEvent) => {
      if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) {
        return
      }
      const target = event.target
      const hasOwnKeys = target instanceof HTMLElement && (
        target.isContentEditable || Boolean(target.closest('input, textarea, select, header, footer, [role="slider"]'))
      )
      if (hasOwnKeys || document.querySelector('[role="dialog"]')) {
        return
      }
      const isSpread = window.matchMedia('(min-width: 60rem)').matches
      switch (event.key) {
        case 'Home':
          turnTo(1)
          break
        case 'End':
          if (next <= LAST_PAGE || !isSpread) {
            turnTo(isSpread ? LAST_PAGE - 1 : LAST_PAGE)
          }
          break
        case 'ArrowLeft':
        case 'ArrowRight':
          if ((event.key === 'ArrowRight') === (dir === 'ltr')) {
            turnTo(isSpread ? next : page + 1)
          } else {
            turnTo(isSpread ? previous : page - 1)
          }
          break
        default:
          return
      }
      event.preventDefault()
    }
    window.addEventListener('keydown', handleKey)
    return () => window.removeEventListener('keydown', handleKey)
  }, [dir, next, page, previous, turnTo])

  return (
    <Desk>
      <Heading>{t('nav.guide')}</Heading>
      <Reader $open={!isCover}>
        <Utility>
          <div role="status" aria-atomic="true">
            {isCover ? t('guide.cover') : (
              <>
                <SpreadLabel>{t('guide.spread', { first, last: first + 1, total: LAST_PAGE, title })}</SpreadLabel>
                <PageLabel>{t('guide.page', { page, total: LAST_PAGE })}</PageLabel>
              </>
            )}
          </div>
          <Shortcuts>
            <Contents onClick={() => turnTo(2)}>
              <svg width="15" height="15" viewBox="0 0 16 16" stroke="currentColor" aria-hidden="true">
                <path d="M1 3h2m2 0h10M1 8h2m2 0h10M1 13h2m2 0h10" />
              </svg>
              {t('guide.contents')}
            </Contents>
            <Turn disabled={isCover} aria-label={t('guide.previousSpread')} onClick={() => turnTo(previous)}>
              <Chevron $previous />
            </Turn>
            <Turn disabled={next > LAST_PAGE} aria-label={t('guide.nextSpread')} onClick={() => turnTo(next)}>
              <Chevron />
            </Turn>
          </Shortcuts>
          <ChapterMenu onTurn={turnTo} />
        </Utility>
        <Book>
          <Tabs aria-label={t('guide.chapters')}>
            {CHAPTERS.map((entry, index) => (
              <Tab
                key={entry.id}
                $turned={page >= entry.page}
                aria-current={entry === chapter ? 'location' : undefined}
                onClick={() => turnTo(entry.page)}
              >
                <TabLabel>
                  <b>{index + 1}</b>
                  {t(`guide.${entry.id}.tab`)}
                </TabLabel>
              </Tab>
            ))}
          </Tabs>
          {!isCover && <Edge $side="start" />}
          <Edge $side="end" />
          {isCover ? (
            <Leaf>
              <GuideCover onOpen={() => turnTo(2)} />
            </Leaf>
          ) : (
            [first, first + 1].map(number => (
              <Leaf key={number} $other={page !== number} $side={number === first ? 'start' : 'end'}>
                <GuidePage number={number} onTurn={turnTo} />
              </Leaf>
            ))
          )}
          {!isCover && <Spine />}
          <Turn $margin $side="start" disabled={isCover} aria-label={t('guide.previousSpread')} onClick={() => turnTo(previous)}>
            <Chevron $previous />
          </Turn>
          <Turn $margin $side="end" disabled={next > LAST_PAGE} aria-label={t('guide.nextSpread')} onClick={() => turnTo(next)}>
            <Chevron />
          </Turn>
        </Book>
      </Reader>
      <MobileControls aria-label={t('nav.guide')}>
        <Turn $mobile disabled={isCover} aria-label={t('guide.previousPage')} onClick={() => turnTo(page - 1)}>
          <Chevron $previous />
          {t('guide.previous')}
        </Turn>
        <Turn $mobile disabled={page === LAST_PAGE} aria-label={t('guide.nextPage')} onClick={() => turnTo(page + 1)}>
          {t('guide.next')}
          <Chevron />
        </Turn>
      </MobileControls>
    </Desk>
  )
}
