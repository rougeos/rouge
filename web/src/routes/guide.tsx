import type { FC } from 'react'
import { createFileRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { AgentDemo } from '../components/guide/agentDemo'
import { CHAPTERS } from '../components/guide/chapters'
import { ChapterNav } from '../components/guide/chapterNav'
import { DesktopTour } from '../components/guide/desktopTour'
import { GuideCover } from '../components/guide/guideCover'
import { GuideReference } from '../components/guide/guideReference'
import { HomeExplorer } from '../components/guide/homeExplorer'
import { SafetyDemo } from '../components/guide/safetyDemo'
import { SnapshotDemo } from '../components/guide/snapshotDemo'
import { UpdateDemo } from '../components/guide/updateDemo'
import { DEFAULT_LOCALE, translate, useTranslations } from '../i18n'

//
// Constants.
//

const DEMOS = {
  desktop: DesktopTour,
  home: HomeExplorer,
  safety: SafetyDemo,
  updates: UpdateDemo,
  snapshots: SnapshotDemo,
  agents: AgentDemo,
}

//
// Style.
//

const Chapter = tiwi.section`
  guide-width
  scroll-mt-[70px]
  sm:scroll-mt-12
  py-20
  sm:py-28
  [&+section]:border-t
  [&+section]:border-line-1
`

const Intro = tiwi.header`
  mb-8
  grid
  gap-4
  md:mb-12
  md:grid-cols-2
  md:items-end
  md:gap-12
`

const NumberLine = tiwi.p`
  guide-label
  mb-3
  flex
  items-center
  gap-3
  text-[color:var(--guide-gold)]
  before:h-0.5
  before:w-7
  before:bg-accent
`

const Title = tiwi.h2`
  text-[clamp(32px,4vw,48px)]
  font-semibold
  leading-[1.08]
  tracking-[-0.035em]
  text-balance
`

const Lead = tiwi.p`
  guide-muted
  max-w-[52ch]
  text-pretty
  text-base
  leading-relaxed
  lg:text-lg
  lg:leading-relaxed
`

//
// Component.
//

const GuidePage: FC = () => {
  const t = useTranslations()

  return (
    <article data-guide="">
      <GuideCover />
      <ChapterNav />
      {CHAPTERS.map(({ id, number }) => {
        const Demo = DEMOS[id]
        return (
          <Chapter key={id} id={id} aria-labelledby={`${id}-heading`}>
            <Intro>
              <div>
                <NumberLine>{t('guide.chapter', { number, topic: t(`guide.${id}.topic`) })}</NumberLine>
                <Title id={`${id}-heading`}>{t(`guide.${id}.title`)}</Title>
              </div>
              <Lead>{t(`guide.${id}.intro`, { brand: BRAND.name })}</Lead>
            </Intro>
            <Demo />
          </Chapter>
        )
      })}
      <GuideReference />
    </article>
  )
}

export const Route = createFileRoute('/guide')({
  head: () => ({
    meta: [
      { title: BRAND.pageTitle('nav.guide') },
      { name: 'description', content: translate(DEFAULT_LOCALE, 'guide.description') },
    ],
  }),
  component: GuidePage,
})
