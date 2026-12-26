import { useEffect, useState, type FC } from 'react'
import { createLink } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import type { RfdHeading, RfdMeta } from '../lib/rfds'
import { RfdReferences } from './rfdReferences'
import { RfdStatusBadge } from './rfdStatusBadge'

//
// Props.
//

interface RfdRailProps {
  readonly rfd: RfdMeta
  readonly headings: readonly RfdHeading[]
}

//
// Style.
//

const Rail = tiwi.aside`
  hidden
  lg:block
  sticky
  top-24
  max-h-[calc(100dvh-7.5rem)]
  overflow-y-auto
  self-start
  space-y-6
  px-1
  py-1
  text-xs
`

const Label = tiwi.h2`
  rfd-label
  mb-4
`

const SectionLink = tiwi.a`
  rfd-focus
  rfd-muted
  block
  border-s-2
  border-line-1
  ps-4
  py-2
  leading-snug
  hover:text-primary
  aria-[current]:text-primary
  aria-[current]:font-semibold
  aria-[current]:border-accent

  ${{
    nested: `
      ps-7
    `,
  }}
`

const Details = tiwi.dl`
  border-y
  border-line-1
  py-5
  space-y-3
`

const Field = tiwi.div`
  flex
  items-baseline
  justify-between
  gap-4
  leading-snug
  text-end
`

const Term = tiwi.dt`
  rfd-muted
  font-medium
`

const Area = createLink(tiwi.a`
  rfd-focus
  rfd-action
`)

const DateText = tiwi.time`
  font-mono
  tabular-nums
  text-code-xs
`

const Source = tiwi.a`
  rfd-focus
  rfd-action
  inline-flex
  gap-2
  items-center
  font-medium
  border-t
  border-line-1
  w-full
  pt-4
`

//
// Component.
//

export const RfdRail: FC<RfdRailProps> = props => {
  const { rfd, headings } = props
  const t = useTranslations()
  const [active, setActive] = useState(headings[0]?.slug)

  useEffect(() => {
    const sections = headings.map(heading => document.getElementById(heading.slug)).reverse()
    const update = () => {
      // Pick the last heading past the reading line, even between long sections.
      const line = Math.max(100, window.innerHeight * 0.22)
      // A short final section may never reach that line.
      const isAtEnd = window.scrollY + window.innerHeight >= document.documentElement.scrollHeight - 1
      const current = isAtEnd
        ? sections[0]
        : sections.find(section => section !== null && section.getBoundingClientRect().top <= line)
      setActive(current?.id ?? headings[0]?.slug)
    }

    update()
    window.addEventListener('scroll', update, { passive: true })
    window.addEventListener('resize', update)
    return () => {
      window.removeEventListener('scroll', update)
      window.removeEventListener('resize', update)
    }
  }, [headings])

  return (
    <Rail aria-label={t('rfds.detail.metaLabel')}>
      {headings.length > 0 ? (
        <nav aria-labelledby="rfd-contents">
          <Label id="rfd-contents">{t('rfds.detail.contents')}</Label>
          {headings.map(heading => (
            <SectionLink
              key={heading.slug}
              href={`#${heading.slug}`}
              aria-current={active === heading.slug ? 'location' : undefined}
              $nested={heading.level > 2}
            >
              {heading.title}
            </SectionLink>
          ))}
        </nav>
      ) : undefined}
      <Details>
        <Field>
          <Term>{t('rfds.detail.status')}</Term>
          <dd><RfdStatusBadge status={rfd.status} /></dd>
        </Field>
        <Field>
          <Term>{t('rfds.detail.date')}</Term>
          <dd><DateText dateTime={rfd.date}>{rfd.date}</DateText></dd>
        </Field>
        <Field>
          <Term>{t('rfds.detail.category')}</Term>
          <dd>
            <Area to="/rfds" search={{ category: rfd.category }} hash="decisions">
              {rfd.category}
            </Area>
          </dd>
        </Field>
      </Details>
      <RfdReferences rfd={rfd} isInRail />
      <Source href={rfd.rawSourceUrl} target="_blank" rel="noreferrer">
        {t('rfds.detail.source')}
        <span aria-hidden="true">↗</span>
      </Source>
    </Rail>
  )
}
