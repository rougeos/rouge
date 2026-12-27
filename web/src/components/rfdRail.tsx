import { useEffect, useState, type FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import type { RfdHeading } from '../lib/rfds'

//
// Props.
//

interface RfdRailProps {
  readonly headings: readonly RfdHeading[]
}

//
// Style.
//

const Rail = tiwi.nav`
  sticky
  top-24
  hidden
  max-h-[calc(100dvh-7.5rem)]
  overflow-y-auto
  self-start
  text-xs
  lg:block
`

const Label = tiwi.h2`
  mb-3
  font-semibold
  text-primary
`

const SectionLink = tiwi.a`
  site-focus
  block
  border-s
  border-line-1
  ps-4
  py-2
  leading-snug
  text-secondary
  hover:text-primary
  focus-visible:-outline-offset-2
  aria-[current]:text-primary
  aria-[current]:font-medium
  aria-[current]:border-accent

  ${{
    nested: `
      ps-7
    `,
  }}
`

//
// Component.
//

export const RfdRail: FC<RfdRailProps> = props => {
  const { headings } = props
  const t = useTranslations()
  const [active, setActive] = useState('at-a-glance')

  useEffect(() => {
    const sections = headings.map(heading => document.getElementById(heading.slug)).reverse()
    const update = () => {
      // The last section may be too short to reach the reading line.
      const line = Math.max(100, window.innerHeight * 0.2)
      const isAtEnd = window.scrollY + window.innerHeight >= document.documentElement.scrollHeight - 1
      const current = isAtEnd
        ? sections[0]
        : sections.find(section => section !== null && section.getBoundingClientRect().top <= line)
      setActive(current?.id ?? 'at-a-glance')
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
    <Rail aria-labelledby="rfd-contents">
      <Label id="rfd-contents">{t('rfds.detail.contents')}</Label>
      <SectionLink href="#at-a-glance" aria-current={active === 'at-a-glance' ? 'location' : undefined}>
        {t('rfds.detail.glance')}
      </SectionLink>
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
    </Rail>
  )
}
