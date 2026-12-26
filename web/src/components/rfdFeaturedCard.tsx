import type { FC } from 'react'
import { createLink } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import type { RfdMeta } from '../lib/rfds'
import { RfdStatusBadge } from './rfdStatusBadge'

//
// Props.
//

interface RfdFeaturedCardProps {
  readonly rfd: RfdMeta
}

//
// Style.
//

const CardAnchor = tiwi.a`
  group
  flex
  h-full
  min-w-0
  flex-col
  justify-between
  gap-4
  rounded-2xl
  border
  border-line-0
  bg-surface-2
  p-5
  transition-colors
  hover:border-line-1
  hover:bg-fill-1
  sm:p-6

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const CardLink = createLink(CardAnchor)

const TopGroup = tiwi.div`
  space-y-3
`

const MetaRow = tiwi.div`
  flex
  flex-wrap
  items-center
  justify-between
  gap-2
`

const IdentityCluster = tiwi.div`
  flex
  items-center
  gap-2
`

const IdBadge = tiwi.span`
  inline-flex
  items-center
  rounded-md
  border
  border-line-1
  bg-surface-1
  px-2
  py-0.5
  font-mono
  text-code-xs
  font-medium
  tabular-nums
  text-primary
`

const ReadingTime = tiwi.span`
  font-mono
  text-code-xs
  tabular-nums
  text-secondary-solid
`

const Title = tiwi.h3`
  text-base
  leading-snug
  font-semibold
  text-primary
  transition-colors
  group-hover:text-accent-hover
  sm:text-lg
`

const Tldr = tiwi.p`
  line-clamp-3
  text-sm
  leading-relaxed
  text-secondary
`

const FooterRow = tiwi.div`
  flex
  items-center
  justify-between
  gap-3
  border-t
  border-line-0
  pt-3
`

const CategoryLabel = tiwi.span`
  truncate
  text-xs
  text-secondary-solid
`

const ArrowCue = tiwi.span`
  shrink-0
  text-xs
  font-medium
  text-secondary
  transition-colors
  group-hover:text-primary
`

//
// Component.
//

export const RfdFeaturedCard: FC<RfdFeaturedCardProps> = props => {
  const { rfd } = props
  const t = useTranslations()

  return (
    <CardLink to="/rfds/$id" params={{ id: rfd.id }}>
      <TopGroup>
        <MetaRow>
          <IdentityCluster>
            <IdBadge>{rfd.id}</IdBadge>
            <RfdStatusBadge status={rfd.status} />
          </IdentityCluster>
          <ReadingTime>{t('rfds.readingMinutes', { minutes: rfd.readingMinutes })}</ReadingTime>
        </MetaRow>

        <Title>{rfd.title}</Title>
        <Tldr>{rfd.tldr}</Tldr>
      </TopGroup>

      <FooterRow>
        <CategoryLabel>{rfd.category}</CategoryLabel>
        <ArrowCue aria-hidden="true">&rarr;</ArrowCue>
      </FooterRow>
    </CardLink>
  )
}
