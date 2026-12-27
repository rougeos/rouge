import type { AnimationEvent, FC } from 'react'
import { useCallback, useEffect, useState } from 'react'
import { Button } from '@base-ui/react/button'
import { getRouteApi } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { useLocale } from '../../i18n'
import { CHAPTERS, LAST_PAGE, chapterFor } from './chapters'
import { ChapterMenu } from './chapterMenu'
import { GuideCover } from './guideCover'
import { GuidePage } from './guidePage'

//
// Types.
//

type TurnKind =
  | 'spread-forward'
  | 'spread-backward'
  | 'open'
  | 'close'
  | 'single-forward'
  | 'single-backward'

interface ActiveTurn {
  readonly id: number
  readonly kind: TurnKind
  readonly fromPage: number
  readonly toPage: number
  readonly fromFirst: number
  readonly toFirst: number
}

//
// Constants.
//

const route = getRouteApi('/guide')
const TURN_DURATION_MS = 360
const noop = () => {}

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
  flex
  max-[60rem]:overflow-x-clip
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
  z-[2]
  hidden
  w-[10%]
  min-[60rem]:block
`

const Leaf = tiwi.div`
  w-full
  min-w-0
  ${{
    other: `
      hidden
      min-[60rem]:block
    `,
    motion: {
      openStart: `guide-open-start`,
      openEnd: `guide-open-end`,
      closeCover: `guide-close-cover`,
      singleReveal: `guide-single-reveal`,
    },
  }}
`

const LeafContent = tiwi.div`
  h-full
  w-full
  [container-type:inline-size]
`

const FlipLeaf = tiwi.div`
  guide-flip-leaf
  pointer-events-none
  absolute
  inset-y-0
  z-[3]
  hidden
  w-1/2
  min-[60rem]:block
  ${{
    direction: {
      forward: `
        end-0
        guide-flip-forward
      `,
      backward: `
        start-0
        guide-flip-backward
      `,
    },
  }}
`

const FlipFace = tiwi.div`
  guide-flip-face
  ${{
    back: `guide-flip-face-back`,
  }}
`

const FaceShade = tiwi.div`
  pointer-events-none
  absolute
  inset-0
  ${{
    kind: {
      frontForward: `guide-face-shade-front-forward`,
      frontBackward: `guide-face-shade-front-backward`,
      backForward: `guide-face-shade-back-forward`,
      backBackward: `guide-face-shade-back-backward`,
    },
  }}
`

const TurnShadow = tiwi.div`
  pointer-events-none
  absolute
  inset-y-0
  z-[2]
  hidden
  w-1/2
  min-[60rem]:block
  ${{
    kind: {
      liftEnd: `
        end-0
        guide-shadow-lift-end
      `,
      liftStart: `
        start-0
        guide-shadow-lift-start
      `,
      landStart: `
        start-0
        guide-shadow-land-start
      `,
      landEnd: `
        end-0
        guide-shadow-land-end
      `,
    },
  }}
`

const MobileSheet = tiwi.div`
  pointer-events-none
  absolute
  inset-0
  z-[3]
  bg-(--paper)
  min-[60rem]:hidden
  ${{
    direction: {
      forward: `guide-single-out`,
      backward: `guide-single-in`,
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
  const [lastPage, setLastPage] = useState(page)
  const [turn, setTurn] = useState<ActiveTurn>()

  if (page !== lastPage) {
    setLastPage(page)
    const isReduced = typeof window !== 'undefined'
      && window.matchMedia('(prefers-reduced-motion: reduce)').matches
    const isDesktop = typeof window !== 'undefined'
      && window.matchMedia('(min-width: 60rem)').matches

    if (isReduced) {
      setTurn(undefined)
    } else {
      const fromFirst = lastPage - lastPage % 2
      const toFirst = page - page % 2
      let kind: TurnKind | undefined
      if (isDesktop) {
        if (lastPage === 1 && page > 1) {
          kind = 'open'
        } else if (lastPage > 1 && page === 1) {
          kind = 'close'
        } else if (fromFirst !== toFirst) {
          kind = toFirst > fromFirst ? 'spread-forward' : 'spread-backward'
        }
      } else {
        kind = page > lastPage ? 'single-forward' : 'single-backward'
      }

      setTurn(kind !== undefined ? {
        id: (turn?.id ?? 0) + 1,
        kind,
        fromPage: lastPage,
        toPage: page,
        fromFirst,
        toFirst,
      } : undefined)
    }
  }

  useEffect(() => {
    if (turn === undefined) {
      return
    }
    const timer = window.setTimeout(() => {
      setTurn(current => (current?.id === turn.id ? undefined : current))
    }, TURN_DURATION_MS + 60)
    return () => window.clearTimeout(timer)
  }, [turn])

  const handleTurnAnimationEnd = useCallback((event: AnimationEvent<HTMLDivElement>) => {
    if (event.target !== event.currentTarget || turn === undefined) {
      return
    }
    const finishedId = turn.id
    setTurn(current => (current?.id === finishedId ? undefined : current))
  }, [turn])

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

  const isSpreadForward = turn?.kind === 'spread-forward'
  const isSpreadBackward = turn?.kind === 'spread-backward'
  const isOpening = turn?.kind === 'open'
  const isClosing = turn?.kind === 'close'
  const isSingleForward = turn?.kind === 'single-forward'
  const isSingleBackward = turn?.kind === 'single-backward'

  // During a 3D desktop spread flip, the stationary base holds the steady side from the previous
  // spread while the newly revealed side sits ready beneath the turning leaf. On mobile backward
  // turns, keep the outgoing page steady in the visible slot while the incoming page swings over it.
  const startNumber = isSpreadForward && turn !== undefined
    ? turn.fromFirst
    : isSingleBackward && turn !== undefined
      ? turn.fromPage
      : first
  const endNumber = isSpreadBackward && turn !== undefined ? turn.fromFirst + 1 : first + 1

  const mobileBasePage = isSingleBackward && turn !== undefined ? turn.fromPage : page
  const isStartHiddenOnMobile = !isSingleBackward && mobileBasePage !== first
  const isEndHiddenOnMobile = isSingleBackward || mobileBasePage !== first + 1
  const mobileSheetPage = isSingleForward && turn !== undefined
    ? turn.fromPage
    : isSingleBackward && turn !== undefined
      ? turn.toPage
      : undefined

  const renderPageContent = (pageNumber: number, onPageTurn: (target: number) => void) => (
    pageNumber === 1
      ? <GuideCover onOpen={() => onPageTurn(2)} />
      : <GuidePage number={pageNumber} onTurn={onPageTurn} />
  )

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
        <Book data-turn-kind={turn?.kind}>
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
            <Leaf
              key={isClosing && turn !== undefined ? `cover-${turn.id}` : 'cover'}
              $motion={isClosing ? 'closeCover' : isSingleForward ? 'singleReveal' : undefined}
              onAnimationEnd={isClosing ? handleTurnAnimationEnd : undefined}
            >
              <LeafContent>
                {renderPageContent(mobileBasePage, turnTo)}
              </LeafContent>
            </Leaf>
          ) : (
            <>
              <Leaf
                key={isOpening && turn !== undefined ? `open-start-${turn.id}` : 'spread-start'}
                $other={isStartHiddenOnMobile}
                $motion={isOpening ? 'openStart' : isSingleForward && !isStartHiddenOnMobile ? 'singleReveal' : undefined}
                onAnimationEnd={isOpening ? handleTurnAnimationEnd : undefined}
              >
                <LeafContent>
                  <GuidePage number={startNumber} onTurn={turnTo} />
                </LeafContent>
              </Leaf>
              <Leaf
                key={isOpening && turn !== undefined ? `open-end-${turn.id}` : 'spread-end'}
                $other={isEndHiddenOnMobile}
                $motion={isOpening ? 'openEnd' : isSingleForward && !isEndHiddenOnMobile ? 'singleReveal' : undefined}
              >
                <LeafContent>
                  <GuidePage number={endNumber} onTurn={turnTo} />
                </LeafContent>
              </Leaf>
            </>
          )}
          {!isCover && <Spine />}
          {turn !== undefined && (isSpreadForward || isSpreadBackward) && (
            <>
              <TurnShadow
                key={`lift-${turn.id}`}
                $kind={isSpreadForward ? 'liftEnd' : 'liftStart'}
                aria-hidden="true"
              />
              <TurnShadow
                key={`land-${turn.id}`}
                $kind={isSpreadForward ? 'landStart' : 'landEnd'}
                aria-hidden="true"
              />
              <FlipLeaf
                key={`flip-${turn.id}`}
                $direction={isSpreadForward ? 'forward' : 'backward'}
                aria-hidden="true"
                onAnimationEnd={handleTurnAnimationEnd}
              >
                <FlipFace>
                  <LeafContent>
                    <GuidePage number={isSpreadForward ? turn.fromFirst + 1 : turn.fromFirst} onTurn={noop} />
                  </LeafContent>
                  <FaceShade $kind={isSpreadForward ? 'frontForward' : 'frontBackward'} />
                </FlipFace>
                <FlipFace $back>
                  <LeafContent>
                    <GuidePage number={isSpreadForward ? turn.toFirst : turn.toFirst + 1} onTurn={noop} />
                  </LeafContent>
                  <FaceShade $kind={isSpreadForward ? 'backForward' : 'backBackward'} />
                </FlipFace>
              </FlipLeaf>
            </>
          )}
          {turn !== undefined && mobileSheetPage !== undefined && (
            <MobileSheet
              key={`mobile-${turn.id}`}
              $direction={isSingleForward ? 'forward' : 'backward'}
              aria-hidden="true"
              onAnimationEnd={handleTurnAnimationEnd}
            >
              <LeafContent>
                {renderPageContent(mobileSheetPage, noop)}
              </LeafContent>
            </MobileSheet>
          )}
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
