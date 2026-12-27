import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'

//
// Style.
//

const Journey = tiwi.div`
  flex
  h-full
  flex-col
  bg-surface-1
  text-primary
  [container-type:inline-size]
`

const Landscape = tiwi.div`
  cosmos-mountain
  flex
  flex-1
  flex-col
  justify-end
  bg-cover
  bg-center
  p-[7cqw]
  product-on-photo
  text-primary
`

const Destination = tiwi.p`
  text-[clamp(18px,7cqw,46px)]
  leading-tight
  font-semibold
  tracking-[-0.05em]
`

const DateLine = tiwi.p`
  mt-1
  text-[clamp(11px,3.4cqw,17px)]
`

const Service = tiwi.div`
  mx-[6cqw]
  flex
  items-center
  gap-[2cqw]
  border-b
  border-line-1
  py-[clamp(12px,5cqw,26px)]
  text-[clamp(11px,3.4cqw,17px)]
  font-medium
  last:border-0
  @max-[230px]:[&_svg]:hidden
`

const Time = tiwi.span`
  ms-auto
  tabular-nums
`

//
// Component.
//

export const Timetable: FC = () => {
  const t = useTranslations()

  return (
    <Journey>
      <Landscape>
        <Destination>{t('cosmos.trainTitle')}</Destination>
        <DateLine>{t('cosmos.trainText')}</DateLine>
      </Landscape>
      {(['fast', 'slow'] as const).map(service => (
        <Service key={service}>
          <ProductGlyph name="train" />
          {t(`cosmos.${service}Train`)}
          <Time>{t(service === 'fast' ? 'cosmos.tripFast' : 'cosmos.tripSlow')}</Time>
        </Service>
      ))}
    </Journey>
  )
}
