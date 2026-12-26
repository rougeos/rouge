import type { FC } from 'react'
import { createLink } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { formatRfdId } from '../lib/rfds'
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
  border-line-1
  last:border-b-0
`

const RowAnchor = tiwi.a`
  group
  rfd-focus
  rfd-columns
  grid
  max-md:grid-cols-[auto_1fr_auto]
  items-baseline
  max-md:gap-3
  py-5
  md:py-6
`

const RowLink = createLink(RowAnchor)

const Id = tiwi.span`
  rfd-ink
  font-mono
  text-sm
  tabular-nums
  font-medium
`

const Description = tiwi.div`
  min-w-0
  col-span-full
  row-start-2
  md:row-start-auto
  md:col-span-1
`

const Title = tiwi.h3`
  text-[17px]
  leading-snug
  tracking-[-0.025em]
  font-semibold
  group-hover:underline
  decoration-accent
  underline-offset-4
`

const Summary = tiwi.p`
  rfd-muted
  mt-1.5
  text-sm
  leading-relaxed
  text-pretty
`

const Area = tiwi.span`
  rfd-muted
  col-span-full
  row-start-3
  text-xs
  leading-relaxed
  md:row-start-auto
  md:col-span-1
`

const DateText = tiwi.time`
  rfd-muted
  font-mono
  tabular-nums
  text-code-xs
  text-end
  whitespace-nowrap
`

//
// Component.
//

export const RfdRow: FC<RfdRowProps> = props => {
  const { rfd } = props

  return (
    <RowItem>
      <RowLink to="/rfds/$id" params={{ id: rfd.id }}>
        <Id>{formatRfdId(rfd.id)}</Id>
        <Description>
          <Title>{rfd.title}</Title>
          <Summary>{rfd.tldr}</Summary>
        </Description>
        <RfdStatusBadge status={rfd.status} />
        <Area>{rfd.category}</Area>
        <DateText dateTime={rfd.date}>{rfd.date}</DateText>
      </RowLink>
    </RowItem>
  )
}
