import type { FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useTranslations } from '../../i18n'
import { GuideMark } from './guideMark'

//
// Props.
//

interface GuideCoverProps {
  readonly onOpen: () => void
}

//
// Style.
//

const Jacket = tiwi.div`
  guide-page
  relative
  flex
  flex-col
  bg-[light-dark(#fcfbf9,#161618)]
  pt-[13cqi]
  pb-[9cqi]
`

const Hinge = tiwi.div`
  guide-binding
  absolute
  inset-y-0
  start-0
  w-[4%]
  rtl:rotate-180
`

const Title = tiwi.h2`
  text-[8.35cqi]
  leading-[1.1]
  font-semibold
  tracking-[-.059em]
`

const Subtitle = tiwi.p`
  mt-2
  text-[clamp(1.125rem,4.4cqi,1.55rem)]
  leading-tight
  tracking-[-.034em]
  text-secondary
`

const Impression = tiwi.div`
  grid
  flex-1
  place-items-center
  py-10
`

const Imprint = tiwi.div`
  flex
  flex-col-reverse
  items-center
  justify-between
  gap-4
  text-xs
  text-secondary
  min-[60rem]:flex-row
`

const Open = tiwi(Button)`
  flex
  items-center
  gap-2
  text-[15px]
  font-medium
  text-primary
  underline-offset-4
  after:absolute
  after:inset-0
  hover:underline
  focus-visible:after:ring-2
  focus-visible:after:ring-focus-ring
`

const Arrow = tiwi.span`
  size-2
  -rotate-45
  border-e-[1.5px]
  border-b-[1.5px]
  rtl:rotate-[135deg]
`

//
// Component.
//

export const GuideCover: FC<GuideCoverProps> = props => {
  const { onOpen } = props
  const t = useTranslations()

  return (
    <Jacket>
      <Hinge />
      <Title>{t('guide.welcome', { brand: BRAND.name })}</Title>
      <Subtitle>{t('nav.guide')}</Subtitle>
      <Impression><GuideMark /></Impression>
      <Imprint>
        {t('guide.edition')}
        <Open onClick={onOpen}>{t('guide.open')}<Arrow /></Open>
      </Imprint>
    </Jacket>
  )
}
