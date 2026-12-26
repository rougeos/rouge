import { useEffect, useRef, useState } from 'react'
import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { CHAPTERS } from './chapters'
import type { ChapterId } from './chapters'
import { GuideIcon } from './guideIcon'

//
// Style.
//

const Dock = tiwi.div`
  pointer-events-none
  sticky
  top-[68px]
  z-20
  h-0
  px-3
`

const Strip = tiwi.nav`
  guide-glass
  invisible
  mx-auto
  flex
  w-fit
  max-w-full
  items-center
  overflow-auto
  rounded-full
  p-1
  opacity-0
  transition-opacity
  [scrollbar-width:none]
  focus-within:visible
  focus-within:opacity-100

  ${{
    docked: `
      visible
      pointer-events-auto
      opacity-100
    `,
  }}
`

const Pill = tiwi.a`
  inline-flex
  h-11
  shrink-0
  items-center
  justify-center
  rounded-full
  px-4
  text-sm
  font-medium
  transition-colors
  hover:bg-fill-2
  aria-[current=location]:bg-inverse
  aria-[current=location]:text-on-inverse
  focus-visible:-outline-offset-2
  sm:px-5
  scroll-mx-4
`

//
// Component.
//

export const ChapterNav: FC = () => {
  const t = useTranslations()
  const strip = useRef<HTMLElement>(null)
  const [current, setCurrent] = useState<ChapterId>()

  useEffect(() => {
    const sections = CHAPTERS.map(({ id }) => ({ id, node: document.getElementById(id) })).reverse()
    const track = () => {
      const edge = Math.max(160, window.innerHeight * 0.32)
      const chapter = sections.find(({ id, node }) => {
        const threshold = id === 'desktop' ? 72 : edge
        return node && node.getBoundingClientRect().top <= threshold
      })
      setCurrent(chapter?.id)
    }
    track()
    document.addEventListener('scroll', track, { passive: true })
    window.addEventListener('resize', track)
    return () => {
      document.removeEventListener('scroll', track)
      window.removeEventListener('resize', track)
    }
  }, [])

  useEffect(() => {
    const bar = strip.current
    const active = bar?.querySelector('[aria-current]')
    if (bar && active) {
      const item = active.getBoundingClientRect()
      const bounds = bar.getBoundingClientRect()
      bar.scrollBy({ left: item.x - bounds.x + (item.width - bounds.width) / 2 })
    }
  }, [current])

  return (
    <Dock>
      <Strip ref={strip} aria-label={t('guide.nav')} $docked={current !== undefined}>
        <Pill href="#guide-top" aria-label={t('guide.top')} title={t('guide.top')}>
          <GuideIcon name="up" />
        </Pill>
        {CHAPTERS.map(({ id }) => (
          <Pill key={id} href={`#${id}`} aria-current={current === id ? 'location' : undefined}>
            {t(`guide.${id}.name`)}
          </Pill>
        ))}
      </Strip>
    </Dock>
  )
}
