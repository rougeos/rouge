import { useState } from 'react'
import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useTranslations } from '../../i18n'
import { AudienceIcon } from './audienceIcon'
import { AudiencePicker } from './audiencePicker'
import { LakeScene } from './lakeScene'

//
// Constants.
//

const MOMENTS = [
  { label: 'pc.updates', icon: 'update', title: 'pc.updates.title', body: 'pc.updates.body', status: 'pc.updates.status', symbol: undefined },
  { label: 'pc.rollback', icon: 'history', title: 'pc.rollback.title', body: 'pc.rollback.body', status: 'pc.rollback.status', symbol: 'check' },
  { label: 'pc.exit', icon: 'exit', title: 'pc.exit.title', body: 'pc.exit.body', status: 'pc.exit.status', symbol: 'windows' },
  { label: 'pc.offline', icon: 'home', title: 'pc.offline.title', body: 'pc.offline.body', status: 'pc.offline.status', symbol: 'account' },
] as const

//
// Style.
//

const Hero = tiwi.header`
  audience-calm
  pb-10
  pt-8
  sm:pb-16
  lg:pt-16
`

const Introduction = tiwi.div`
  mx-auto
  grid
  w-[90%]
  max-w-[1120px]
  items-end
  gap-5
  text-center
  lg:grid-cols-[49%_1fr]
  lg:gap-6
  lg:text-start
`

const Label = tiwi.p`
  flex
  flex-wrap
  items-center
  justify-center
  gap-2
  text-base
  font-semibold
  tracking-tight
  lg:justify-start
`

const Title = tiwi.h1`
  mt-4
  whitespace-pre-line
  text-[clamp(46px,7vw,88px)]
  leading-[1]
  font-[650]
  tracking-[-0.055em]
  lg:text-[clamp(66px,6.75vw,86px)]
`

const Lead = tiwi.p`
  mx-auto
  mb-5
  max-w-[25em]
  text-balance
  text-lg
  leading-[1.5]
  tracking-[-0.015em]
  text-secondary
  lg:mx-0
  lg:mb-7
  lg:text-xl
  lg:leading-[1.5]
`

const Wallpaper = tiwi.div`
  audience-lake
  relative
  isolate
  mx-auto
  flex
  mt-6
  min-h-[414px]
  w-[92%]
  max-w-[1184px]
  items-end
  justify-center
  overflow-hidden
  rounded-[28px]
  p-4
  sm:mt-10
  sm:min-h-[458px]
  md:aspect-[2.24]
  md:items-center
  md:justify-start
  md:px-[5%]
`

const Panel = tiwi.div`
  audience-note
  grid
  min-h-[222px]
  w-full
  max-w-[405px]
  content-center
  justify-items-start
  gap-2.5
  rounded-[24px]
  p-5
  shadow-floating
  md:gap-3
  md:min-h-[310px]
  md:p-9
`

const Stamp = tiwi.div`
  flex
  items-center
  gap-3
  text-xs
  font-medium
  text-secondary
`

const Mark = tiwi.span`
  audience-tile
  grid
  size-10
  md:size-12
  place-items-center
  rounded-2xl
`

const Message = tiwi.h2`
  text-balance
  text-[clamp(24px,3vw,32px)]
  leading-[1.1]
  font-[640]
  tracking-[-0.045em]
`

const Body = tiwi.p`
  text-base
  leading-[1.4]
  text-primary
  md:min-h-[4.35em]
`

const Status = tiwi.p`
  flex
  w-full
  items-center
  gap-2
  border-t
  border-line-1
  pt-3
  text-sm
  font-medium
`

const Progress = tiwi.span`
  h-1.5
  flex-1
  rounded-full
  bg-accent
`

const Complete = tiwi.span`
  grid
  size-5
  place-items-center
  rounded-full
  bg-accent
  audience-bright
  text-primary
`

//
// Component.
//

export const PcHero: FC = () => {
  const t = useTranslations()
  const [index, setIndex] = useState(0)
  const moment = MOMENTS[index]

  return (
    <Hero>
      <Introduction>
        <div>
          <Label><AudienceIcon name="desktop" size={20} />{t('pc.label', { brand: BRAND.name })}</Label>
          <Title>{t('pc.title')}</Title>
        </div>
        <div>
          <Lead>{t('pc.lead', { brand: BRAND.name })}</Lead>
          <AudiencePicker label="pc.moments" options={MOMENTS} index={index} onSelect={setIndex} />
        </div>
      </Introduction>
      <Wallpaper data-moment={moment.icon}>
        <LakeScene />
        <Panel aria-live="polite" aria-atomic="true">
          <Stamp>
            <Mark><AudienceIcon name={moment.icon} size={28} /></Mark>
            {t('audience.illustration')}
          </Stamp>
          <Message>{t(moment.title)}</Message>
          <Body>{t(moment.body)}</Body>
          <Status>
            {moment.symbol ? (
              <Complete><AudienceIcon name={moment.symbol} size={15} /></Complete>
            ) : (
              <Progress />
            )}
            {t(moment.status)}
          </Status>
        </Panel>
      </Wallpaper>
    </Hero>
  )
}
