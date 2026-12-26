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

const Card = tiwi.section`
  overflow-hidden
  rounded-2xl
  border
  border-line-0
  bg-surface-2
`

const CardHeader = tiwi.div`
  flex
  items-center
  gap-2
  border-b
  border-line-0
  bg-surface-3
  px-4
  py-2.5
  sm:px-5
`

const AccentPip = tiwi.span`
  h-2
  w-2
  shrink-0
  rounded-full
  bg-accent
`

const CardHeading = tiwi.h2`
  text-xs
  font-semibold
  tracking-wide
  uppercase
  text-secondary-solid
`

const List = tiwi.dl`
  divide-y
  divide-line-0
`

const Row = tiwi.div`
  grid
  grid-cols-1
  gap-1.5
  px-4
  py-4
  sm:grid-cols-12
  sm:gap-4
  sm:px-5
`

const Term = tiwi.dt`
  text-xs
  font-semibold
  text-secondary-solid
  sm:col-span-3
  sm:pt-0.5
`

const Value = tiwi.dd`
  text-sm
  leading-relaxed
  sm:col-span-9

  ${{
    emphasis: {
      primary: `
        font-medium
        text-primary
      `,
      standard: `
        text-primary
      `,
      tradeoff: `
        text-secondary
      `,
    },
  }}
`

//
// Component.
//

export const RfdAtAGlance: FC<RfdAtAGlanceProps> = props => {
  const { rfd } = props
  const t = useTranslations()

  return (
    <Card aria-labelledby="rfd-at-a-glance-heading">
      <CardHeader>
        <AccentPip aria-hidden="true" />
        <CardHeading id="rfd-at-a-glance-heading">{t('rfds.glance.label')}</CardHeading>
      </CardHeader>

      <List>
        <Row>
          <Term>{t('rfds.glance.tldr')}</Term>
          <Value $emphasis="primary">{rfd.tldr}</Value>
        </Row>

        <Row>
          <Term>{t('rfds.glance.whyItMatters')}</Term>
          <Value $emphasis="standard">{rfd.whyItMatters}</Value>
        </Row>

        <Row>
          <Term>{t('rfds.glance.keyTradeoff')}</Term>
          <Value $emphasis="tradeoff">{rfd.keyTradeoff}</Value>
        </Row>
      </List>
    </Card>
  )
}
