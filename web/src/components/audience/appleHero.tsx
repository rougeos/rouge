import { useState } from 'react'
import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useTranslations } from '../../i18n'
import { AudiencePicker } from './audiencePicker'
import { DesktopWindow } from './desktopWindow'

//
// Constants.
//

const APPS = [
  { label: 'audience.files', icon: 'folder' },
  { label: 'audience.preview', icon: 'photo' },
] as const

//
// Style.
//

const Studio = tiwi.header`
  audience-studio
  pt-12
  text-center
  md:pt-[76px]
`

const Copy = tiwi.div`
  mx-auto
  w-[90%]
  max-w-[1120px]
`

const Signature = tiwi.p`
  flex
  items-center
  justify-center
  gap-3
  text-lg
  font-semibold
  tracking-[-0.035em]
  sm:text-xl
`

const Controls = tiwi.span`
  audience-controls
`

const Title = tiwi.h1`
  mt-5
  text-balance
  text-[clamp(50px,7vw,90px)]
  leading-[1.02]
  font-[650]
  tracking-[-0.058em]
`

const Lead = tiwi.p`
  mx-auto
  mt-5
  mb-7
  max-w-[670px]
  text-balance
  text-lg
  leading-[1.5]
  font-medium
  tracking-[-0.02em]
  text-secondary
  sm:text-xl
  sm:leading-[1.5]
`

const Wallpaper = tiwi.div`
  audience-wallpaper
  relative
  isolate
  mx-auto
  mt-7
  aspect-[1/1.08]
  w-[92%]
  max-w-[1184px]
  overflow-hidden
  rounded-[28px]
  sm:mt-9
  sm:aspect-[1.9]
`

const Window = tiwi.div`
  audience-focus
  absolute
  w-[86%]
  sm:w-[59%]
  ${{
    front: `
      start-[10%]
      top-[31%]
      z-10
      sm:start-[35%]
      sm:top-[16%]
    `,
    back: `
      start-[4%]
      top-[6%]
      scale-[0.95]
      sm:start-[3%]
      sm:top-[10%]
    `,
  }}
`

const Current = tiwi.span`
  sr-only
`

//
// Component.
//

export const AppleHero: FC = () => {
  const t = useTranslations()
  const [index, setIndex] = useState(1)

  return (
    <Studio>
      <Copy>
        <Signature><Controls aria-hidden="true" />{t('apple.label', { brand: BRAND.name })}</Signature>
        <Title>{t('apple.title')}</Title>
        <Lead>{t('apple.lead')}</Lead>
        <AudiencePicker label="apple.focus" options={APPS} index={index} onSelect={setIndex} />
      </Copy>
      <Wallpaper>
        <Window $front={index === 0} $back={index !== 0}>
          <DesktopWindow shot="files" isPriority />
        </Window>
        <Window $front={index === 1} $back={index !== 1}>
          <DesktopWindow shot="preview" isPriority />
        </Window>
        <Current aria-live="polite">{t(APPS[index].label)}</Current>
      </Wallpaper>
    </Studio>
  )
}
