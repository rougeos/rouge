import type { FC } from 'react'
import tiwi from 'tiwi'
import { interpolateBrand } from '../content/guide'
import type { GuideSectionData } from '../content/guide'
import { useTranslations } from '../i18n'

//
// Props.
//

interface GuideTocProps {
  readonly sections: readonly GuideSectionData[]
  readonly rfdCount: number
  readonly layout: 'inline' | 'rail'
}

//
// Style.
//

const InlineNav = tiwi.nav`
  rounded-xl
  border
  border-line-0
  bg-surface-2
  px-4
  py-3.5
  xl:hidden
`

const InlineHeading = tiwi.p`
  mb-2.5
  text-xs
  font-semibold
  tracking-wide
  uppercase
  text-secondary-solid
`

const InlineList = tiwi.ul`
  flex
  flex-wrap
  gap-x-4
  gap-y-1.5
`

const InlineItem = tiwi.li`
  list-none
`

const InlineAnchor = tiwi.a`
  inline-flex
  min-h-8
  items-center
  rounded-sm
  text-xs
  font-medium
  text-secondary
  transition-colors
  hover:text-primary
  sm:min-h-0

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const RailAside = tiwi.aside`
  hidden
  w-48
  shrink-0
  xl:block
`

const RailSticky = tiwi.div`
  sticky
  top-20
  space-y-4
  ps-4
  border-s
  border-line-0
`

const RailHeading = tiwi.p`
  text-xs
  font-semibold
  tracking-wide
  uppercase
  text-secondary-solid
`

const RailList = tiwi.ul`
  space-y-2
`

const RailItem = tiwi.li`
  list-none
`

const RailAnchor = tiwi.a`
  block
  rounded-sm
  text-xs
  leading-snug
  text-secondary
  transition-colors
  hover:text-primary

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const RfdMeta = tiwi.p`
  border-t
  border-line-0
  pt-3
  font-mono
  text-code-xs
  tabular-nums
  text-secondary-solid
`

//
// Component.
//

export const GuideToc: FC<GuideTocProps> = props => {
  const { sections, rfdCount, layout } = props
  const t = useTranslations()

  if (sections.length === 0) {
    return undefined
  }

  if (layout === 'inline') {
    return (
      <InlineNav aria-label={t('guide.toc.ariaLabel')}>
        <InlineHeading>{t('guide.toc.heading')}</InlineHeading>
        <InlineList>
          {sections.map(section => (
            <InlineItem key={section.id}>
              <InlineAnchor href={`#${section.id}`}>
                {interpolateBrand(section.title)}
              </InlineAnchor>
            </InlineItem>
          ))}
        </InlineList>
      </InlineNav>
    )
  }

  return (
    <RailAside aria-label={t('guide.toc.ariaLabel')}>
      <RailSticky>
        <RailHeading>{t('guide.toc.heading')}</RailHeading>
        <nav aria-label={t('guide.toc.ariaLabel')}>
          <RailList>
            {sections.map(section => (
              <RailItem key={section.id}>
                <RailAnchor href={`#${section.id}`}>
                  {interpolateBrand(section.title)}
                </RailAnchor>
              </RailItem>
            ))}
          </RailList>
        </nav>
        {rfdCount > 0 ? (
          <RfdMeta>{t('guide.toc.rfdsCount', { count: rfdCount })}</RfdMeta>
        ) : undefined}
      </RailSticky>
    </RailAside>
  )
}
