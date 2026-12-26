import type { FC } from 'react'
import tiwi from 'tiwi'
import {
  getAdjacentGuideChapters,
  getGuideChapters,
  interpolateBrand,
} from '../content/guide'
import type { GuideChapter, GuideChapterStatus } from '../content/guide'
import { useLocale } from '../i18n'
import type { MessageKey } from '../i18n'
import { Eyebrow } from './eyebrow'
import { GuideMobileNav } from './guideMobileNav'
import { GuidePagination } from './guidePagination'
import { GuideRfdLinks } from './guideRfdLinks'
import { GuideSection } from './guideSection'
import { GuideSidebar } from './guideSidebar'
import { GuideToc } from './guideToc'

//
// Props.
//

interface GuideLayoutProps {
  readonly chapter: GuideChapter
}

//
// Constants.
//

const STATUS_LABEL_KEY: Record<GuideChapterStatus, MessageKey> = {
  active: 'guide.status.active',
  'in-development': 'guide.status.in-development',
  planned: 'guide.status.planned',
  proposal: 'guide.status.proposal',
}

//
// Style.
//

const Outer = tiwi.div`
  mx-auto
  w-full
  max-w-6xl
  px-4
  py-8
  sm:px-6
  sm:py-12
`

const ThreeZone = tiwi.div`
  flex
  flex-col
  lg:flex-row
  lg:items-start
  lg:gap-10
  xl:gap-12
`

const ArticleColumn = tiwi.article`
  min-w-0
  flex-1
  max-w-3xl
  space-y-8
`

const ChapterHeader = tiwi.header`
  space-y-4
`

const MetaRow = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-2.5
`

const StatusPill = tiwi.span`
  inline-flex
  items-center
  gap-1.5
  rounded-full
  border
  border-line-1
  bg-surface-2
  px-2.5
  py-0.5
  text-xs
  font-medium
  text-secondary
`

const StatusDot = tiwi.span`
  h-1.5
  w-1.5
  shrink-0
  rounded-full

  ${{
    status: {
      active: `
        bg-positive
      `,
      'in-development': `
        bg-accent
      `,
      planned: `
        bg-warning
      `,
      proposal: `
        bg-status-violet
      `,
    },
  }}
`

const Title = tiwi.h1`
  text-3xl
  leading-tight
  font-semibold
  tracking-tight
  text-primary
  sm:text-4xl
`

const Lead = tiwi.p`
  text-base
  leading-relaxed
  text-secondary
  sm:text-lg
`

const StatusNote = tiwi.p`
  rounded-xl
  border
  border-line-0
  bg-surface-2
  px-3.5
  py-2.5
  text-xs
  leading-relaxed
  text-secondary
`

const SectionsStack = tiwi.div`
  space-y-10
`

const ChapterRfdsCard = tiwi.section`
  space-y-3
  rounded-2xl
  border
  border-line-0
  bg-surface-2
  p-5
`

const ChapterRfdsHeading = tiwi.h2`
  text-sm
  font-semibold
  text-primary
`

const ChapterRfdsDescription = tiwi.p`
  text-xs
  leading-relaxed
  text-secondary
`

//
// Component.
//

export const GuideLayout: FC<GuideLayoutProps> = props => {
  const { chapter } = props
  const { locale, t } = useLocale()
  const chapters = getGuideChapters(locale)
  const adjacent = getAdjacentGuideChapters(locale, chapter.slug)

  return (
    <Outer>
      <GuideMobileNav chapters={chapters} activeChapter={chapter} />

      <ThreeZone>
        <GuideSidebar chapters={chapters} activeSlug={chapter.slug} />

        <ArticleColumn>
          <ChapterHeader>
            <MetaRow>
              <Eyebrow>{t('guide.chapter.eyebrow', { number: chapter.number })}</Eyebrow>
              <StatusPill>
                <StatusDot $status={chapter.status} aria-hidden="true" />
                <span>{t(STATUS_LABEL_KEY[chapter.status])}</span>
              </StatusPill>
            </MetaRow>

            <Title>{interpolateBrand(chapter.title)}</Title>
            <Lead>{interpolateBrand(chapter.lead)}</Lead>
            <StatusNote>{interpolateBrand(chapter.statusNote)}</StatusNote>
          </ChapterHeader>

          <GuideToc
            sections={chapter.sections}
            rfdCount={chapter.rfds.length}
            layout="inline"
          />

          <SectionsStack>
            {chapter.sections.map(section => (
              <GuideSection key={section.id} section={section} chapters={chapters} />
            ))}
          </SectionsStack>

          {chapter.rfds.length > 0 ? (
            <ChapterRfdsCard aria-labelledby="chapter-rfds-heading">
              <ChapterRfdsHeading id="chapter-rfds-heading">
                {t('guide.rfds.chapterHeading')}
              </ChapterRfdsHeading>
              <ChapterRfdsDescription>{t('guide.rfds.chapterDescription')}</ChapterRfdsDescription>
              <GuideRfdLinks ids={chapter.rfds} />
            </ChapterRfdsCard>
          ) : undefined}

          <GuidePagination previous={adjacent.previous} next={adjacent.next} />
        </ArticleColumn>

        <GuideToc sections={chapter.sections} rfdCount={chapter.rfds.length} layout="rail" />
      </ThreeZone>
    </Outer>
  )
}
