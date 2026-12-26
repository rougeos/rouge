import type { FC } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { getGuideChapterPath } from '../content/guide'
import type { GuideChapter } from '../content/guide'
import { useLocale } from '../i18n'

//
// Props.
//

interface GuidePaginationProps {
  readonly previous: GuideChapter | undefined
  readonly next: GuideChapter | undefined
}

//
// Style.
//

const Nav = tiwi.nav`
  space-y-5
  border-t
  border-line-0
  pt-8
`

const AdjacentGrid = tiwi.div`
  grid
  grid-cols-1
  gap-3
  sm:grid-cols-2
`

const CardLink = tiwi(Link)`
  flex
  min-w-0
  flex-col
  gap-1
  rounded-xl
  border
  border-line-0
  bg-surface-2
  p-4
  transition-colors
  hover:border-line-1
  hover:bg-fill-1

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring

  ${{
    align: {
      start: `
        items-start
        text-start
      `,
      end: `
        items-start
        text-start
        sm:items-end
        sm:text-end
      `,
    },
  }}
`

const EmptySlot = tiwi.div`
  hidden
  sm:block
`

const DirectionLabel = tiwi.span`
  text-xs
  font-medium
  text-secondary-solid
`

const ChapterNumber = tiwi.span`
  font-mono
  text-code-xs
  font-medium
  tabular-nums
  text-secondary
`

const ChapterTitle = tiwi.span`
  text-sm
  font-medium
  text-primary
`

const FooterRow = tiwi.div`
  flex
  flex-wrap
  items-center
  justify-end
`

const RfdsLink = tiwi(Link)`
  inline-flex
  min-h-10
  items-center
  gap-1.5
  rounded-lg
  px-2
  py-1.5
  -me-2
  text-xs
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

//
// Component.
//

export const GuidePagination: FC<GuidePaginationProps> = props => {
  const { previous, next } = props
  const { t, localize } = useLocale()

  return (
    <Nav aria-label={t('guide.pagination.ariaLabel')}>
      <AdjacentGrid>
        {previous !== undefined ? (
          <CardLink to={localize(getGuideChapterPath(previous.slug))} $align="start">
            <DirectionLabel>&larr; {t('guide.pagination.previous')}</DirectionLabel>
            <ChapterNumber>{t('guide.chapter.eyebrow', { number: previous.number })}</ChapterNumber>
            <ChapterTitle>{previous.shortTitle}</ChapterTitle>
          </CardLink>
        ) : (
          <EmptySlot />
        )}

        {next !== undefined ? (
          <CardLink to={localize(getGuideChapterPath(next.slug))} $align="end">
            <DirectionLabel>{t('guide.pagination.next')} &rarr;</DirectionLabel>
            <ChapterNumber>{t('guide.chapter.eyebrow', { number: next.number })}</ChapterNumber>
            <ChapterTitle>{next.shortTitle}</ChapterTitle>
          </CardLink>
        ) : (
          <EmptySlot />
        )}
      </AdjacentGrid>

      <FooterRow>
        <RfdsLink to={localize('/rfds')}>
          <span>{t('guide.pagination.allRfds')}</span>
          <span aria-hidden="true">&rarr;</span>
        </RfdsLink>
      </FooterRow>
    </Nav>
  )
}
