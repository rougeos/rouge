import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useTranslations } from '../../i18n'
import { CHAPTERS } from './chapters'
import { GuideIcon } from './guideIcon'
import { Ridge } from './ridge'

//
// Style.
//

const Cover = tiwi.header`
  guide-sky
  scroll-mt-14
  relative
  isolate
  overflow-clip
`

const Panorama = tiwi.div`
  guide-panorama
  pointer-events-none
  absolute
  -z-10
  bottom-0
  end-0
  h-[245px]
  w-full
  sm:h-full
  sm:w-[76%]
  sm:max-w-[1350px]
  rtl:-scale-x-100
`

const Introduction = tiwi.div`
  guide-width
  pt-12
  pb-[230px]
  sm:py-20
  sm:pb-32
  lg:pt-24
  lg:pb-36
`

const Edition = tiwi.div`
  guide-label
  flex
  items-center
  gap-3
`

const Headline = tiwi.h1`
  mt-5
  max-w-[7.3em]
  text-[clamp(42px,6vw,72px)]
  font-semibold
  tracking-[-0.045em]
  leading-[1.01]
  text-balance
`

const Lead = tiwi.p`
  guide-muted
  mt-5
  max-w-[26rem]
  text-base
  leading-relaxed
  text-pretty
  sm:w-[46%]
  lg:text-lg
  lg:leading-relaxed
`

const Index = tiwi.nav`
  guide-width
  relative
  -mt-12
  grid
  grid-cols-3
  gap-2.5
  sm:-mt-16
  sm:gap-4
  lg:grid-cols-6
`

const Card = tiwi.a`
  guide-tile
  group
  flex
  flex-col
  items-start
  gap-2
  rounded-[20px]
  p-3
  min-[380px]:p-3.5
  transition
  motion-safe:hover:-translate-y-1
  sm:gap-3
  sm:rounded-[24px]
  sm:p-5
`

const NumberLine = tiwi.span`
  guide-label
  guide-muted
  mb-1
  flex
  w-full
  items-center
  justify-between
  sm:mb-3
`

const Arrow = tiwi.span`
  -rotate-45
  transition-transform
  group-hover:rotate-0
  rtl:-scale-x-100
`

const Label = tiwi.span`
  text-xs
  min-[380px]:text-sm
  font-semibold
  tracking-tight
  sm:text-lg
`

//
// Component.
//

export const GuideCover: FC = () => {
  const t = useTranslations()

  return (
    <>
      <Cover id="guide-top">
        <Panorama><Ridge /></Panorama>
        <Introduction>
          <Edition>
            <GuideIcon name="compass" size={26} isIllustrated />
            {t('guide.edition')}
          </Edition>
          <Headline>{t('guide.title', { brand: BRAND.name })}</Headline>
          <Lead>{t('guide.description')}</Lead>
        </Introduction>
      </Cover>
      <Index aria-label={t('guide.index')}>
        {CHAPTERS.map(chapter => (
          <Card key={chapter.id} href={`#${chapter.id}`}>
            <NumberLine>
              {chapter.number}
              <Arrow><GuideIcon name="arrow" size={17} /></Arrow>
            </NumberLine>
            <GuideIcon name={chapter.id} size={34} isIllustrated />
            <Label>{t(`guide.${chapter.id}.name`)}</Label>
          </Card>
        ))}
      </Index>
    </>
  )
}
