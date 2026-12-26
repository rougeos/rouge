import type { FC } from 'react'
import { createLink } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { formatRfdId } from '../lib/rfds'
import type { RfdMeta } from '../lib/rfds'

//
// Props.
//

interface RfdFeaturedCardProps {
  readonly rfd: RfdMeta
  readonly isLead: boolean
}

//
// Style.
//

const Anchor = tiwi.a`
  group
  block
  min-w-0
  rfd-focus
  rfd-feature
  py-5

  ${{
    lead: `
      rfd-paper
      md:grid
      md:row-span-3
      md:grid-rows-subgrid
      md:gap-y-0
      p-6
      md:max-lg:p-4
      lg:p-7
    `,
  }}
`

const CardLink = createLink(Anchor)

const Identity = tiwi.div`
  flex
  items-start
  justify-between
  gap-2
`

const Id = tiwi.span`
  flex
  items-center
  gap-2
  font-mono
  text-lg
  leading-none
  tracking-tight
  font-medium
  tabular-nums

  ${{
    lead: `
      pt-1
      text-[30px]
      leading-none
      tracking-[-0.055em]
      lg:text-[34px]
    `,
  }}
`

const Arrow = tiwi.svg`
  size-4
  shrink-0
  rfd-muted
  rtl:-scale-x-100
  motion-safe:transition-transform
  motion-safe:group-hover:-translate-y-0.5
`

const Area = tiwi.p`
  rfd-ink
  mt-2.5
  font-mono
  text-code-xs
  leading-snug
`

const Sketch = tiwi.svg`
  shrink-0
  w-20
  -mt-1
  md:max-lg:w-16
  lg:w-[94px]
`

const Title = tiwi.h3`
  mt-4
  font-semibold
  tracking-[-0.03em]
  text-[17px]
  text-balance
  leading-[1.25]

  ${{
    lead: `
      mt-6
      text-[22px]
      md:max-lg:text-[20px]
      lg:text-[24px]
    `,
  }}
`

const Summary = tiwi.p`
  rfd-muted
  mt-2
  text-sm
  leading-relaxed
  text-pretty

  ${{
    lead: `
      mt-3
      text-[15px]
      leading-[1.6]
    `,
  }}
`

//
// Component.
//

export const RfdFeaturedCard: FC<RfdFeaturedCardProps> = props => {
  const { rfd, isLead } = props

  return (
    <CardLink to="/rfds/$id" params={{ id: rfd.id }} $lead={isLead}>
      <Identity>
        <div>
          <Id $lead={isLead}>
            {formatRfdId(rfd.id)}
            <Arrow viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.5" aria-hidden="true">
              <path d="M3 13 13 3M4 3h9v9" />
            </Arrow>
          </Id>
          <Area>{rfd.category}</Area>
        </div>
        {isLead ? (
          <Sketch viewBox="0 0 96 76" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinejoin="round" aria-hidden="true">
            <path d="M4 8h8M8 4v8M84 68h8m-4-4v8M4 68h8m-4-4v8M84 8h8m-4-4v8" opacity=".45" strokeWidth="1" />
            {rfd.id === 'D18' ? (
              <g>
                <path d="m48 5 34 17v32L48 71 14 54V22Zm0 0v32L14 54m34-17 34 17" strokeDasharray="3 3" opacity=".55" />
                <path d="m14 38 17-8 17 8v18l-17 8-17-8Zm0 0 17 9 17-9M31 47v17" fill="var(--rfd-sheet)" />
                <path d="m48 38 17-8 17 8v18l-17 8-17-8Zm0 0 17 9 17-9M65 47v17" fill="var(--rfd-sheet)" />
                <path d="m31 22 17-9 17 9v17l-17 9-17-9Zm0 0 17 9 17-9M48 31v17" fill="var(--color-accent)" />
              </g>
            ) : rfd.id === 'D25' ? (
              <g transform="skewY(-15) translate(0 12)">
                <path d="M15 14h21l6 7h31v35H15Z" />
                <path d="M19 23h21l6 7h31v30H19Z" fill="var(--rfd-sheet)" />
                <path d="M23 32h21l6 7h31v26H23Z" fill="var(--color-accent)" />
                <path d="M30 46h16M30 51h8" stroke="#633200" />
              </g>
            ) : (
              <g>
                <rect x="13" y="12" width="64" height="45" rx="5" />
                <path d="M13 24h64M19 18h3m3 0h3m3 0h3M30 24v33M18 31h7m-7 5h5" />
                <path d="M49 35 79 49 66 53 76 65l-7 5-9-13-6 11Z" fill="var(--color-accent)" />
              </g>
            )}
          </Sketch>
        ) : undefined}
      </Identity>
      <Title $lead={isLead}>{rfd.title}</Title>
      <Summary $lead={isLead}>{rfd.tldr}</Summary>
    </CardLink>
  )
}
