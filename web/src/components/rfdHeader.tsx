import type { FC } from 'react'
import { createLink, Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import { formatRfdId } from '../lib/rfds'
import type { RfdMeta } from '../lib/rfds'
import { RfdPlate } from './rfdPlate'
import { RfdStatusBadge } from './rfdStatusBadge'

//
// Props.
//

interface RfdHeaderProps {
  readonly rfd: RfdMeta
}

//
// Style.
//

const Header = tiwi.header`
  rfd-grid
  overflow-hidden
`

const Inner = tiwi.div`
  rfd-frame
  pt-5
  pb-24
  sm:pt-8
  sm:pb-28
  lg:pb-24
`

const Links = tiwi.div`
  flex
  justify-between
  items-center
  gap-3
  text-sm
  font-medium
`

const BackLink = tiwi(Link)`
  rfd-focus
  rfd-action
  inline-flex
  min-h-11
  items-center
  gap-2
  rtl:[&>span]:-scale-x-100
`

const SourceLink = tiwi.a`
  rfd-action
  rfd-focus
  inline-flex
  min-h-11
  items-center
  gap-2
`

const Layout = tiwi.div`
  grid
  mt-8
  items-center
  lg:grid-cols-[minmax(0,1fr)_17rem]
  lg:gap-14
  lg:mt-6
`

const Meta = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-x-4
  gap-y-3
  text-sm
`

const Identity = tiwi.div`
  flex
  items-center
  gap-4
  w-full
  sm:w-auto
`

const Number = tiwi.span`
  rfd-ink
  font-mono
  font-medium
  tracking-[-0.05em]
  tabular-nums
  text-[28px]
  leading-none
  sm:text-[34px]
`

const AreaLink = createLink(tiwi.a`
  rfd-focus
  font-medium
  hover:underline
  underline-offset-4
  decoration-accent
`)

const DateText = tiwi.time`
  rfd-muted
  font-mono
  text-code-xs
  tabular-nums
`

const Title = tiwi.h1`
  mt-5
  text-balance
  font-semibold
  text-[clamp(30px,4.2vw,48px)]
  leading-[1.08]
  tracking-[-0.05em]
`

const Notice = tiwi.p`
  mt-4
  font-medium
  text-sm
`

//
// Component.
//

export const RfdHeader: FC<RfdHeaderProps> = props => {
  const { rfd } = props
  const t = useTranslations()

  return (
    <Header>
      <Inner>
        <Links>
          <BackLink to="/rfds">
            <span aria-hidden="true">←</span>
            {t('rfds.detail.back')}
          </BackLink>
          <SourceLink href={rfd.rawSourceUrl} target="_blank" rel="noreferrer">
            {t('rfds.detail.source')}
            <span aria-hidden="true">↗</span>
          </SourceLink>
        </Links>
        <Layout>
          <div>
            <Meta>
              <Identity>
                <Number>{formatRfdId(rfd.id)}</Number>
                <RfdStatusBadge status={rfd.status} isPill />
              </Identity>
              <AreaLink to="/rfds" search={{ category: rfd.category }} hash="decisions">
                {rfd.category}
              </AreaLink>
              <DateText dateTime={rfd.date}>{rfd.date}</DateText>
            </Meta>
            <Title>{rfd.title}</Title>
            {rfd.status === 'superseded' ? (
              <Notice role="note">{t('rfds.detail.supersededNotice')}</Notice>
            ) : undefined}
          </div>
          <RfdPlate isCompact />
        </Layout>
      </Inner>
    </Header>
  )
}
