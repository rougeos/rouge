import type { FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import type { Page } from './previewData'
import { Timetable } from './timetable'

//
// Props.
//

interface PreviewPageProps {
  readonly page: Page
  readonly onFollow?: () => void
}

//
// Style.
//

const View = tiwi.div`
  relative
  h-full
  min-w-0
  flex-1
  overflow-hidden
  rounded-[10px]
  bg-surface-1
  text-start
  shadow-sm
  [container-type:inline-size]
`

const Spread = tiwi.div`
  flex
  h-full
  flex-col
  justify-between
  bg-cover
  bg-center
  px-[6cqw]
  py-[min(5cqw,42px)]
  product-on-photo
  text-primary
  ${{
    photo: {
      journal: `cosmos-mountain`,
      huts: `cosmos-mountain bg-[position:85%_bottom] bg-[length:auto_145%] bg-no-repeat`,
      prism: `cosmos-prism`,
      process: `cosmos-prism bg-[position:85%_center] bg-[length:auto_150%]`,
    },
  }}
`

const Masthead = tiwi.div`
  flex
  items-center
  justify-between
  gap-2
  border-b
  border-white/50
  pb-[2cqw]
`

const Publication = tiwi.div`
  flex
  items-center
  gap-[1cqw]
  text-[clamp(14px,3.3cqw,32px)]
  font-semibold
  tracking-[-0.055em]
  [&_svg]:size-[1.25em]
`

const Issue = tiwi.span`
  text-end
  font-mono
  text-[clamp(9px,1.5cqw,13px)]
  tracking-[0.075em]
  uppercase
  @max-[305px]:hidden
`

const Article = tiwi.div`
  my-auto
  @min-[650px]:mb-[11%]
  @min-[900px]:mb-[5%]
  max-w-[95%]
  py-3
`

const Kicker = tiwi.p`
  mb-[2cqw]
  font-mono
  text-[clamp(9px,1.5cqw,13px)]
  tracking-[0.15em]
  uppercase
`

const Title = tiwi.p`
  font-serif
  text-[clamp(28px,11.8cqw,112px)]
  leading-[0.94]
  tracking-[-0.045em]
  text-balance
  drop-shadow-[0_2px_12px_#11062f30]
  ${{
    article: `text-[clamp(24px,7.2cqw,64px)] leading-[1.04]`,
    modern: `font-sans font-medium`,
  }}
`

const Excerpt = tiwi.p`
  mt-2
  max-w-[38ch]
  text-[clamp(12px,2cqw,18px)]
  leading-snug
  text-pretty
`

const Read = tiwi(Button)`
  mt-[4cqw]
  inline-flex
  min-h-8
  items-center
  gap-2
  rounded-full
  border
  border-white/60
  bg-black/15
  px-3
  text-[clamp(11px,1.7cqw,15px)]
  font-medium
  backdrop-blur-sm
  hover:bg-black/40
  @min-[500px]:min-h-10
  @min-[500px]:px-5
`

const Letter = tiwi.div`
  mx-auto
  flex
  h-full
  max-w-[620px]
  flex-col
  justify-center
  gap-[clamp(10px,3cqw,18px)]
  px-[min(8cqw,60px)]
  text-[clamp(12px,3cqw,17px)]
  leading-snug
`

const Subject = tiwi.p`
  border-b
  border-line-1
  pb-[3cqw]
  text-[clamp(17px,5cqw,27px)]
  leading-tight
  font-semibold
  tracking-[-0.035em]
`

const Sender = tiwi.div`
  flex
  items-center
  gap-2
  font-semibold
`

const Avatar = tiwi.span`
  product-on-photo
  cosmos-mountain
  grid
  size-[clamp(28px,8cqw,44px)]
  place-items-center
  rounded-full
  bg-cover
  text-primary
`

const Sheet = tiwi.div`
  flex
  h-full
  flex-col
  justify-center
  bg-surface-1
  p-[8cqw]
  ${{
    scene: {
      map: `[background:repeating-radial-gradient(ellipse_at_15%_120%,#0a664011_0_1px,transparent_2px_18px),#e6efe3] product-on-paper`,
      color: `[background:linear-gradient(145deg,#ffeff1,#ffc797_45%,#d085ff_85%)] product-on-paper`,
      type: `bg-[#ffe3c4] product-on-paper`,
      code: `cosmos-night product-on-photo`,
    },
  }}
  text-primary
`

//
// Component.
//

export const PreviewPage: FC<PreviewPageProps> = props => {
  const { page, onFollow } = props
  const t = useTranslations()

  if (page === 'mail') {
    return (
      <View>
        <Letter>
          <Subject>{t('cosmos.mailTitle')}</Subject>
          <Sender>
            <Avatar><ProductGlyph name="mountain" /></Avatar>
            {t('cosmos.sender')}
          </Sender>
          <p>{t('cosmos.mailText')}</p>
        </Letter>
      </View>
    )
  }

  if (page === 'train') {
    return <View><Timetable /></View>
  }

  if (page === 'journal' || page === 'prism' || page === 'huts' || page === 'process') {
    const isStudio = page === 'prism' || page === 'process'
    const isStory = page === 'huts' || page === 'process'
    return (
      <View>
        <Spread $photo={page}>
          <Masthead>
            <Publication>
              <ProductGlyph name={isStudio ? 'prism' : 'mountain'} />
              {t(isStudio ? 'cosmos.prism' : 'cosmos.traverse')}
            </Publication>
            <Issue>{t(isStudio ? 'cosmos.prismIssue' : 'cosmos.journalIssue')}</Issue>
          </Masthead>
          <Article>
            <Kicker>{t(`cosmos.${page === 'process' ? 'prism' : page}Kicker`)}</Kicker>
            <Title $article={isStory} $modern={isStudio}>{t(`cosmos.${page}Title`)}</Title>
            {isStory && <Excerpt>{t(`cosmos.${page}Text`)}</Excerpt>}
            {onFollow && (
              <Read onClick={onFollow}>
                {t(`cosmos.${page}Link`)}
                <ProductGlyph name="next" size={14} />
              </Read>
            )}
          </Article>
        </Spread>
      </View>
    )
  }

  return (
    <View>
      <Sheet $scene={page}>
        <Kicker>{t(`cosmos.${page}Tab`)}</Kicker>
        <Title $article>{t(`cosmos.${page}Title`)}</Title>
        <Excerpt>{t(`cosmos.${page}Text`)}</Excerpt>
      </Sheet>
    </View>
  )
}
