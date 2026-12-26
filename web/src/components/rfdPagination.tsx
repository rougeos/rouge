import type { FC } from 'react'
import { createLink } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import { formatRfdId } from '../lib/rfds'
import type { RfdMeta } from '../lib/rfds'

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
  border-line-2
  pt-7
  sm:mt-20
  sm:grid-cols-2
  sm:gap-10
  sm:pt-10
`

const Anchor = tiwi.a`
  group
  rfd-focus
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
  rfd-ink
  rfd-label
  inline-flex
  items-center
  gap-3
`

const Arrow = tiwi.span`
  text-lg
  rtl:-scale-x-100
`

const Title = tiwi.span`
  block
  mt-2
  text-balance
  font-semibold
  tracking-[-0.035em]
  text-lg
  leading-snug
  sm:text-2xl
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
        <PageLink to="/rfds/$id" params={{ id: previous.id }} rel="prev">
          <Direction>
            <Arrow aria-hidden="true">←</Arrow>
            {t('rfds.detail.previous')}
            <span>{formatRfdId(previous.id)}</span>
          </Direction>
          <Title>{previous.title}</Title>
        </PageLink>
      ) : undefined}
      {next ? (
        <PageLink to="/rfds/$id" params={{ id: next.id }} rel="next" $next>
          <Direction>
            <span>{formatRfdId(next.id)}</span>
            {t('rfds.detail.next')}
            <Arrow aria-hidden="true">→</Arrow>
          </Direction>
          <Title>{next.title}</Title>
        </PageLink>
      ) : undefined}
    </Nav>
  )
}
