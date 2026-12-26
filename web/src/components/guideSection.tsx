import type { FC, ReactNode } from 'react'
import { Fragment } from 'react'
import tiwi from 'tiwi'
import { interpolateBrand } from '../content/guide'
import type { GuideChapter, GuideSectionData } from '../content/guide'
import { useTranslations } from '../i18n'
import { GuideDiagram } from './guideDiagram'
import { GuideRfdLinks } from './guideRfdLinks'

//
// Props.
//

interface GuideSectionProps {
  readonly section: GuideSectionData
  readonly chapters: readonly GuideChapter[]
}

//
// Style.
//

const Section = tiwi.section`
  scroll-mt-20
  space-y-4
  border-t
  border-line-0
  pt-8
`

const HeadingRow = tiwi.div`
  flex
  items-baseline
  gap-2
`

const Heading = tiwi.h2`
  text-xl
  leading-snug
  font-semibold
  text-primary
  sm:text-2xl
`

const HeadingAnchor = tiwi.a`
  rounded-sm
  font-mono
  text-code-sm
  text-tertiary-solid
  transition-colors
  hover:text-secondary

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const Paragraph = tiwi.p`
  text-base
  leading-7
  text-primary
`

const InlineCode = tiwi.code`
  rounded-box
  border
  border-line-0
  bg-fill-1
  px-1.5
  py-0.5
  font-mono
  text-code-sm
  text-primary
`

const KeyPointsList = tiwi.ul`
  my-4
  space-y-3
`

const KeyPointItem = tiwi.li`
  flex
  items-start
  gap-3
  rounded-xl
  border
  border-line-0
  bg-surface-2
  p-3.5
`

const KeyPointBullet = tiwi.span`
  mt-2
  h-1.5
  w-1.5
  shrink-0
  rounded-full
  bg-accent
`

const KeyPointContent = tiwi.div`
  min-w-0
  space-y-1
`

const KeyPointTitle = tiwi.p`
  text-sm
  font-semibold
  text-primary
`

const KeyPointBody = tiwi.p`
  text-sm
  leading-relaxed
  text-secondary
`

const CalloutBox = tiwi.aside`
  my-5
  space-y-1.5
  rounded-xl
  border
  p-4

  ${{
    tone: {
      info: `
        border-line-0
        bg-surface-2
      `,
      status: `
        border-notice-line
        bg-notice-fill
      `,
      caution: `
        border-line-1
        bg-surface-2
      `,
    },
  }}
`

const CalloutTitle = tiwi.p`
  text-xs
  font-semibold
  tracking-wide
  uppercase

  ${{
    tone: {
      info: `
        text-secondary-solid
      `,
      status: `
        text-notice-text
      `,
      caution: `
        text-primary
      `,
    },
  }}
`

const CalloutBody = tiwi.p`
  text-sm
  leading-relaxed
  text-primary
`

const RfdRow = tiwi.div`
  pt-1
`

//
// Component.
//

function renderInlineFormatted(raw: string): ReactNode {
  const text = interpolateBrand(raw)
  const parts = text.split(/(`[^`]+`)/g)
  return parts.map((part, index) => {
    if (part.startsWith('`') && part.endsWith('`') && part.length >= 2) {
      return <InlineCode key={index}>{part.slice(1, -1)}</InlineCode>
    }
    return <Fragment key={index}>{part}</Fragment>
  })
}

export const GuideSection: FC<GuideSectionProps> = props => {
  const { section, chapters } = props
  const t = useTranslations()
  const title = interpolateBrand(section.title)

  return (
    <Section id={section.id} aria-labelledby={`${section.id}-heading`}>
      <HeadingRow>
        <Heading id={`${section.id}-heading`}>{title}</Heading>
        <HeadingAnchor href={`#${section.id}`} aria-label={title}>
          #
        </HeadingAnchor>
      </HeadingRow>

      {section.paragraphs.map((paragraph, index) => (
        <Paragraph key={index}>{renderInlineFormatted(paragraph)}</Paragraph>
      ))}

      {section.diagram !== undefined ? (
        <GuideDiagram kind={section.diagram} chapters={chapters} />
      ) : undefined}

      {section.keyPoints !== undefined && section.keyPoints.length > 0 ? (
        <KeyPointsList>
          {section.keyPoints.map(point => (
            <KeyPointItem key={point.title}>
              <KeyPointBullet aria-hidden="true" />
              <KeyPointContent>
                <KeyPointTitle>{renderInlineFormatted(point.title)}</KeyPointTitle>
                <KeyPointBody>{renderInlineFormatted(point.body)}</KeyPointBody>
              </KeyPointContent>
            </KeyPointItem>
          ))}
        </KeyPointsList>
      ) : undefined}

      {section.callout !== undefined ? (
        <CalloutBox $tone={section.callout.tone} role="note">
          <CalloutTitle $tone={section.callout.tone}>
            {interpolateBrand(section.callout.title)}
          </CalloutTitle>
          <CalloutBody>{renderInlineFormatted(section.callout.body)}</CalloutBody>
        </CalloutBox>
      ) : undefined}

      {section.rfds !== undefined && section.rfds.length > 0 ? (
        <RfdRow>
          <GuideRfdLinks ids={section.rfds} label={t('guide.rfds.sectionLabel')} isCompact />
        </RfdRow>
      ) : undefined}
    </Section>
  )
}
