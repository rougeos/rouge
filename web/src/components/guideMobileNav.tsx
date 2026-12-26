import type { FC } from 'react'
import { useEffect, useState } from 'react'
import { Collapsible } from '@base-ui/react/collapsible'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { getGuideChapterPath } from '../content/guide'
import type { GuideChapter } from '../content/guide'
import { useLocale } from '../i18n'

//
// Props.
//

interface GuideMobileNavProps {
  readonly chapters: readonly GuideChapter[]
  readonly activeChapter: GuideChapter
}

//
// Style.
//

const Wrapper = tiwi.div`
  mb-6
  lg:hidden
`

const Card = tiwi.div`
  overflow-hidden
  rounded-xl
  border
  border-line-0
  bg-surface-2
`

const Trigger = tiwi(Collapsible.Trigger)`
  flex
  min-h-12
  w-full
  items-center
  justify-between
  gap-3
  px-4
  py-3
  text-start
  transition-colors
  hover:bg-fill-1
  active:bg-fill-2

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-inset
  focus-visible:ring-focus-ring
`

const TriggerMeta = tiwi.span`
  flex
  min-w-0
  items-center
  gap-2.5
`

const TriggerNumber = tiwi.span`
  inline-flex
  shrink-0
  items-center
  rounded-md
  border
  border-line-1
  bg-surface-1
  px-1.5
  py-0.5
  font-mono
  text-code-xs
  font-medium
  tabular-nums
  text-primary
`

const TriggerTextGroup = tiwi.span`
  flex
  min-w-0
  flex-col
`

const TriggerLabel = tiwi.span`
  text-xs
  text-secondary-solid
`

const TriggerTitle = tiwi.span`
  truncate
  text-sm
  font-medium
  text-primary
`

const Chevron = tiwi.svg`
  h-4
  w-4
  shrink-0
  text-secondary-solid
  transition-transform

  ${{
    open: `
      rotate-180
    `,
  }}
`

const Panel = tiwi(Collapsible.Panel)`
  border-t
  border-line-0
  bg-surface-1
  px-2
  py-2
`

const ChapterList = tiwi.ol`
  space-y-0.5
`

const ChapterItem = tiwi.li`
  list-none
`

const ChapterLink = tiwi(Link)`
  flex
  min-h-11
  items-center
  gap-3
  rounded-lg
  px-3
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

const ItemNumber = tiwi.span`
  w-5
  shrink-0
  font-mono
  text-code-xs
  tabular-nums
  text-secondary-solid
`

const ItemTitle = tiwi.span`
  min-w-0
  truncate
`

//
// Component.
//

export const GuideMobileNav: FC<GuideMobileNavProps> = props => {
  const { chapters, activeChapter } = props
  const { t, localize } = useLocale()
  const [isOpen, setIsOpen] = useState(false)

  useEffect(() => {
    setIsOpen(false)
  }, [activeChapter.slug])

  useEffect(() => {
    if (!isOpen) {
      return
    }
    const handleKeyDown = (event: KeyboardEvent): void => {
      if (event.key === 'Escape') {
        setIsOpen(false)
      }
    }
    window.addEventListener('keydown', handleKeyDown)
    return () => {
      window.removeEventListener('keydown', handleKeyDown)
    }
  }, [isOpen])

  return (
    <Wrapper>
      <Card>
        <Collapsible.Root open={isOpen} onOpenChange={setIsOpen}>
          <Trigger aria-label={t('guide.mobile.toggle')}>
            <TriggerMeta>
              <TriggerNumber>{activeChapter.number}</TriggerNumber>
              <TriggerTextGroup>
                <TriggerLabel>{t('guide.mobile.chaptersLabel')}</TriggerLabel>
                <TriggerTitle>{activeChapter.shortTitle}</TriggerTitle>
              </TriggerTextGroup>
            </TriggerMeta>

            <Chevron
              $open={isOpen}
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth={2}
              strokeLinecap="round"
              strokeLinejoin="round"
              aria-hidden="true"
            >
              <polyline points="6 9 12 15 18 9" />
            </Chevron>
          </Trigger>

          <Panel>
            <nav aria-label={t('guide.sidebar.ariaLabel')}>
              <ChapterList>
                {chapters.map(chapter => {
                  const isActive = chapter.slug === activeChapter.slug
                  return (
                    <ChapterItem key={chapter.slug}>
                      <ChapterLink
                        to={localize(getGuideChapterPath(chapter.slug))}
                        $active={isActive}
                        aria-current={isActive ? 'page' : undefined}
                        onClick={() => setIsOpen(false)}
                      >
                        <ItemNumber>{chapter.number}</ItemNumber>
                        <ItemTitle>{chapter.shortTitle}</ItemTitle>
                      </ChapterLink>
                    </ChapterItem>
                  )
                })}
              </ChapterList>
            </nav>
          </Panel>
        </Collapsible.Root>
      </Card>
    </Wrapper>
  )
}
