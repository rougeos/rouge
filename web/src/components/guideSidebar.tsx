import type { FC } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { getGuideChapterPath } from '../content/guide'
import type { GuideChapter } from '../content/guide'
import { useLocale } from '../i18n'

//
// Props.
//

interface GuideSidebarProps {
  readonly chapters: readonly GuideChapter[]
  readonly activeSlug: string
}

//
// Style.
//

const Aside = tiwi.aside`
  hidden
  w-60
  shrink-0
  lg:block
  xl:w-64
`

const StickyFrame = tiwi.div`
  sticky
  top-20
  max-h-[calc(100vh-6rem)]
  overflow-y-auto
  pe-4
  pb-8
`

const SidebarHeader = tiwi.div`
  mb-4
  flex
  items-center
  justify-between
  gap-2
  px-2.5
`

const SidebarTitle = tiwi.p`
  text-xs
  font-semibold
  tracking-wide
  uppercase
  text-secondary-solid
`

const ProgressBadge = tiwi.span`
  font-mono
  text-code-xs
  tabular-nums
  text-secondary-solid
`

const ChapterList = tiwi.ol`
  space-y-1
`

const ChapterItem = tiwi.li`
  list-none
`

const ChapterLink = tiwi(Link)`
  group
  relative
  flex
  items-center
  gap-2.5
  rounded-lg
  px-2.5
  py-2
  text-sm
  text-secondary
  transition-colors
  hover:bg-fill-1
  hover:text-primary

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring

  ${{
    active: `
      bg-fill-2
      font-medium
      text-primary
      hover:bg-fill-2
    `,
  }}
`

const ActiveBar = tiwi.span`
  h-4
  w-0.5
  shrink-0
  rounded-full
  bg-transparent

  ${{
    active: `
      bg-accent
    `,
  }}
`

const ChapterNumber = tiwi.span`
  w-5
  shrink-0
  font-mono
  text-code-xs
  tabular-nums
  text-secondary-solid

  ${{
    active: `
      text-primary
    `,
  }}
`

const ChapterLabel = tiwi.span`
  min-w-0
  truncate
`

const FooterCard = tiwi.div`
  mt-6
  border-t
  border-line-0
  pt-5
  px-2.5
  space-y-2
`

const FooterHeading = tiwi.p`
  text-xs
  font-medium
  text-secondary-solid
`

const RfdsLink = tiwi(Link)`
  inline-flex
  items-center
  gap-1.5
  rounded-md
  text-xs
  font-medium
  text-primary
  transition-colors
  hover:text-accent-hover

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

//
// Component.
//

export const GuideSidebar: FC<GuideSidebarProps> = props => {
  const { chapters, activeSlug } = props
  const { t, localize } = useLocale()

  const activeIndex = Math.max(
    0,
    chapters.findIndex(chapter => chapter.slug === activeSlug),
  )

  return (
    <Aside aria-label={t('guide.sidebar.ariaLabel')}>
      <StickyFrame>
        <SidebarHeader>
          <SidebarTitle>{t('guide.sidebar.heading')}</SidebarTitle>
          <ProgressBadge>
            {t('guide.sidebar.chapterProgress', {
              current: String(activeIndex + 1).padStart(2, '0'),
              total: String(chapters.length).padStart(2, '0'),
            })}
          </ProgressBadge>
        </SidebarHeader>

        <nav aria-label={t('guide.sidebar.ariaLabel')}>
          <ChapterList>
            {chapters.map(chapter => {
              const isActive = chapter.slug === activeSlug
              return (
                <ChapterItem key={chapter.slug}>
                  <ChapterLink
                    to={localize(getGuideChapterPath(chapter.slug))}
                    $active={isActive}
                    aria-current={isActive ? 'page' : undefined}
                  >
                    <ActiveBar $active={isActive} aria-hidden="true" />
                    <ChapterNumber $active={isActive}>{chapter.number}</ChapterNumber>
                    <ChapterLabel>{chapter.shortTitle}</ChapterLabel>
                  </ChapterLink>
                </ChapterItem>
              )
            })}
          </ChapterList>
        </nav>

        <FooterCard>
          <FooterHeading>{t('guide.sidebar.rfdsHeading')}</FooterHeading>
          <RfdsLink to={localize('/rfds')}>
            <span>{t('guide.sidebar.rfdsLink')}</span>
            <span aria-hidden="true">&rarr;</span>
          </RfdsLink>
        </FooterCard>
      </StickyFrame>
    </Aside>
  )
}
