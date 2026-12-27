import type { FC } from 'react'
import { createLink } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import { formatRfdArea, formatRfdId, type RfdMeta } from '../lib/rfds'
import { SiteArrow } from './siteArrow'

//
// Props.
//

interface RfdRowProps {
  readonly rfd: RfdMeta
}

//
// Style.
//

const Row = createLink(tiwi.a`
  site-focus
  group
  relative
  flex
  flex-wrap
  items-center
  gap-x-3
  gap-y-2
  border-b
  border-line-0
  py-5
  text-xs
  text-secondary
  hover:bg-surface-2
  focus-visible:bg-surface-2
  md:rfd-columns
  md:py-[21px]
`)

const NumberText = tiwi.span`
  font-mono
  text-code-sm
  font-medium
  [color:var(--color-accent)]
  md:text-sm
`

const Entry = tiwi.span`
  grid
  min-w-0
  gap-1
  max-md:order-last
  max-md:w-full
`

const Title = tiwi.strong`
  text-base
  leading-snug
  font-semibold
  tracking-[-0.022em]
  text-primary
  md:text-[17px]
`

const Summary = tiwi.span`
  text-sm
  leading-[1.5]
  text-secondary
`

const DateText = tiwi.time`
  tabular-nums
  md:text-end
`

const Arrow = tiwi.span`
  ms-auto
  text-secondary
  opacity-50
  group-hover:opacity-100
  group-focus-visible:opacity-100
  group-hover:[color:var(--color-accent)]
`

//
// Component.
//

export const RfdRow: FC<RfdRowProps> = props => {
  const { rfd } = props
  const t = useTranslations()
  const id = formatRfdId(rfd.id)

  return (
    <li>
      <Row to="/rfds/$id" params={{ id }}>
        <NumberText>{id}</NumberText>
        <Entry>
          <Title>{rfd.title}</Title>
          <Summary>{rfd.summary}</Summary>
        </Entry>
        <span>{formatRfdArea(rfd.category)}</span>
        <span>{t(`rfds.status.${rfd.status}`)}</span>
        <DateText dateTime={rfd.date}>{rfd.date}</DateText>
        <Arrow><SiteArrow direction="end" /></Arrow>
      </Row>
    </li>
  )
}
