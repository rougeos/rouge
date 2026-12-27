import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import type { RfdMeta } from '../lib/rfds'

//
// Props.
//

interface RfdAtAGlanceProps {
  readonly rfd: RfdMeta
}

//
// Style.
//

const Brief = tiwi.dl`
  mb-9
  grid
  gap-y-4
  scroll-mt-24
  border-s-2
  border-accent
  ps-5
  text-[15px]
  leading-[1.6]
  text-secondary
  sm:mb-12
  sm:ps-6
  sm:text-base
`

const Line = tiwi.div`
  sm:grid
  sm:grid-cols-[6rem_1fr]
  sm:gap-3
`

const Label = tiwi.dt`
  font-semibold
  tracking-[-0.01em]
  text-primary
  max-sm:mb-0.5
`

//
// Component.
//

export const RfdAtAGlance: FC<RfdAtAGlanceProps> = props => {
  const { rfd } = props
  const t = useTranslations()

  return (
    <Brief id="at-a-glance" aria-label={t('rfds.detail.glance')}>
      <Line>
        <Label>{t('rfds.decision')}</Label>
        <dd>{rfd.tldr}</dd>
      </Line>
      <Line>
        <Label>{t('rfds.detail.why')}</Label>
        <dd>{rfd.whyItMatters}</dd>
      </Line>
      <Line>
        <Label>{t('rfds.detail.cost')}</Label>
        <dd>{rfd.keyTradeoff}</dd>
      </Line>
    </Brief>
  )
}
