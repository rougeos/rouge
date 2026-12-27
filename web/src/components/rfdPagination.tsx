import type { FC } from 'react'
import { createLink } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import { formatRfdId } from '../lib/rfds'
import type { RfdMeta } from '../lib/rfds'
import { SiteArrow } from './siteArrow'

//
// Props.
//

interface RfdPaginationProps {
  readonly previous: RfdMeta | undefined
  readonly next: RfdMeta | undefined
}

//
// Style.
//

const Nav = tiwi.nav`
  mt-14
  grid
  gap-5
  border-t
  border-line-1
  pt-7
  sm:mt-16
  sm:grid-cols-2
  sm:gap-10
  sm:pt-8
`

const Anchor = tiwi.a`
  group
  site-focus
  block
  min-w-0

  ${{
    next: `
      text-end
      sm:col-start-2
    `,
  }}
`

const PageLink = createLink(Anchor)

const Direction = tiwi.span`
  text-xs
  text-secondary
  inline-flex
  items-center
  gap-3
`

const Id = tiwi.span`
  font-mono
  [color:var(--color-accent)]
`

const Title = tiwi.span`
  block
  mt-2
  text-balance
  font-semibold
  tracking-[-0.035em]
  text-lg
  leading-snug
  sm:text-xl
  group-hover:underline
  decoration-accent
  underline-offset-4
`

//
// Component.
//

export const RfdPagination: FC<RfdPaginationProps> = props => {
  const { previous, next } = props
  const t = useTranslations()

  return (
    <Nav aria-label={t('rfds.detail.paginationNav')}>
      {previous ? (
        <PageLink to="/rfds/$id" params={{ id: formatRfdId(previous.id) }} rel="prev">
          <Direction>
            <SiteArrow direction="start" />
            {t('rfds.detail.previous')}
            <Id>{formatRfdId(previous.id)}</Id>
          </Direction>
          <Title>{previous.title}</Title>
        </PageLink>
      ) : undefined}
      {next ? (
        <PageLink to="/rfds/$id" params={{ id: formatRfdId(next.id) }} rel="next" $next>
          <Direction>
            <Id>{formatRfdId(next.id)}</Id>
            {t('rfds.detail.next')}
            <SiteArrow direction="end" />
          </Direction>
          <Title>{next.title}</Title>
        </PageLink>
      ) : undefined}
    </Nav>
  )
}
