import type { FC } from 'react'
import { createLink } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import type { RfdMeta } from '../lib/rfds'
import { RfdStatusBadge } from './rfdStatusBadge'

//
// Props.
//

interface RfdRowProps {
  readonly rfd: RfdMeta
}

//
// Style.
//

const RowItem = tiwi.li`
  border-b
  border-line-0
  last:border-b-0
`

const RowAnchor = tiwi.a`
  group
  flex
  flex-col
  gap-2.5
  px-4
  py-4
  transition-colors
  hover:bg-fill-1
  sm:px-5
  md:flex-row
  md:items-start
  md:gap-5

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-inset
  focus-visible:ring-focus-ring
`

const RowLink = createLink(RowAnchor)

const MobileMetaBar = tiwi.div`
  flex
  flex-wrap
  items-center
  justify-between
  gap-2
  md:hidden
`

const IdCluster = tiwi.div`
  flex
  items-center
  gap-2
`

const DesktopIdColumn = tiwi.span`
  hidden
  w-14
  shrink-0
  pt-0.5
  font-mono
  text-code-sm
  font-medium
  tabular-nums
  text-secondary-solid
  transition-colors
  group-hover:text-primary
  md:inline-block
`

const MobileId = tiwi.span`
  font-mono
  text-code-sm
  font-medium
  tabular-nums
  text-secondary-solid
`

const MainColumn = tiwi.div`
  min-w-0
  flex-1
  space-y-1.5
`

const Title = tiwi.h3`
  text-sm
  leading-snug
  font-medium
  text-primary
  sm:text-base
`

const Summary = tiwi.p`
  line-clamp-2
  text-xs
  leading-relaxed
  text-secondary
  sm:text-sm
`

const SubMeta = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-x-3
  gap-y-1
  pt-0.5
`

const CategoryLabel = tiwi.span`
  text-xs
  text-secondary-solid
`

const ReadingTime = tiwi.span`
  font-mono
  text-code-xs
  tabular-nums
  text-secondary-solid
`

const FeaturedTag = tiwi.span`
  inline-flex
  items-center
  rounded-full
  bg-accent-tint
  px-2
  py-0.5
  text-xs
  font-medium
  text-primary
`

const DesktopEndColumn = tiwi.div`
  hidden
  shrink-0
  flex-col
  items-end
  gap-1.5
  pt-0.5
  md:flex
`

const DateText = tiwi.time`
  font-mono
  text-code-xs
  tabular-nums
  text-secondary-solid
`

//
// Component.
//

export const RfdRow: FC<RfdRowProps> = props => {
  const { rfd } = props
  const t = useTranslations()

  return (
    <RowItem>
      <RowLink to="/rfds/$id" params={{ id: rfd.id }}>
        <MobileMetaBar>
          <IdCluster>
            <MobileId>{rfd.id}</MobileId>
            <RfdStatusBadge status={rfd.status} />
          </IdCluster>
          <DateText dateTime={rfd.date}>{rfd.date}</DateText>
        </MobileMetaBar>

        <DesktopIdColumn>{rfd.id}</DesktopIdColumn>

        <MainColumn>
          <Title>{rfd.title}</Title>
          {rfd.tldr.length > 0 ? <Summary>{rfd.tldr}</Summary> : undefined}
          <SubMeta>
            <CategoryLabel>{rfd.category}</CategoryLabel>
            <ReadingTime>{t('rfds.readingMinutes', { minutes: rfd.readingMinutes })}</ReadingTime>
            {rfd.isFeatured ? <FeaturedTag>{t('rfds.featured.badge')}</FeaturedTag> : undefined}
          </SubMeta>
        </MainColumn>

        <DesktopEndColumn>
          <RfdStatusBadge status={rfd.status} />
          <DateText dateTime={rfd.date}>{rfd.date}</DateText>
        </DesktopEndColumn>
      </RowLink>
    </RowItem>
  )
}
