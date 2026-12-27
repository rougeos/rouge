import { useState } from 'react'
import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useTranslations } from '../../i18n'
import { AudienceIcon } from './audienceIcon'
import { AudiencePicker } from './audiencePicker'
import { SystemStack } from './systemStack'

//
// Constants.
//

const LAYERS = [
  { label: 'dev.base', spec: 'dev.base.spec', body: 'dev.base.body', state: 'dev.today' },
  { label: 'dev.containers', spec: 'dev.containers.spec', body: 'dev.containers.body', state: 'dev.today' },
  { label: 'dev.snapshots', spec: 'dev.snapshots.spec', body: 'dev.snapshots.body', state: 'dev.planned' },
  { label: 'dev.consent', spec: 'dev.consent.spec', body: 'dev.consent.body', state: 'dev.proposed' },
] as const

//
// Style.
//

const Blueprint = tiwi.header`
  audience-blueprint
`

const Layout = tiwi.div`
  mx-auto
  grid
  w-[90%]
  max-w-[1184px]
  items-center
  gap-y-4
  py-8
  md:grid-cols-[46%_54%]
  md:gap-y-8
  md:py-24
`

const Introduction = tiwi.div`
  text-center
  md:text-start
`

const Label = tiwi.p`
  flex
  items-center
  justify-center
  gap-3
  font-mono
  text-code-xs
  font-medium
  tracking-[0.1em]
  uppercase
  md:justify-start
`

const Title = tiwi.h1`
  mx-auto
  mt-6
  max-w-[5.2em]
  text-balance
  text-[clamp(56px,12vw,84px)]
  leading-[0.96]
  font-[650]
  tracking-[-0.052em]
  md:mx-0
  md:text-[clamp(60px,7.4vw,100px)]
`

const Lead = tiwi.p`
  mx-auto
  mt-5
  max-w-[25em]
  text-pretty
  text-lg
  leading-[1.5]
  tracking-[-0.018em]
  text-secondary
  md:mx-0
  lg:text-xl
  lg:leading-[1.5]
`

const Select = tiwi.div`
  text-center
  md:text-start
`

const Visual = tiwi.div`
  mx-auto
  w-full
  max-w-[320px]
  md:col-start-2
  md:row-span-3
  md:row-start-1
  sm:max-w-[440px]
  md:max-w-none
`

const Readout = tiwi.div`
  mx-auto
  min-h-28
  w-full
  max-w-[27rem]
  border-s-2
  border-accent
  ps-4
  md:mx-0
  md:min-h-24
`

const Spec = tiwi.p`
  flex
  flex-wrap
  items-center
  gap-x-3
  gap-y-1
  font-mono
  text-code-sm
  font-medium
`

const State = tiwi.span`
  rounded-md
  bg-accent-tint
  px-2
  py-1
  text-code-xs
`

const Explanation = tiwi.p`
  mt-2
  text-base
  leading-[1.5]
  text-primary
`

//
// Component.
//

export const DeveloperHero: FC = () => {
  const t = useTranslations()
  const [index, setIndex] = useState(0)
  const layer = LAYERS[index]

  return (
    <Blueprint>
      <Layout>
        <Introduction>
          <Label><AudienceIcon name="code" />{t('dev.label', { brand: BRAND.name })}</Label>
          <Title>{t('dev.title')}</Title>
          <Lead>{t('dev.lead', { brand: BRAND.name })}</Lead>
        </Introduction>
        <Select>
          <AudiencePicker label="dev.layers" options={LAYERS} index={index} isCompact onSelect={setIndex} />
        </Select>
        <Visual><SystemStack index={index} /></Visual>
        <Readout aria-live="polite" aria-atomic="true">
          <Spec>
            <bdi>{String(index + 1).padStart(2, '0')}</bdi>
            {t(layer.spec)}
            <State>{t(layer.state)}</State>
          </Spec>
          <Explanation>{t(layer.body)}</Explanation>
        </Readout>
      </Layout>
    </Blueprint>
  )
}
