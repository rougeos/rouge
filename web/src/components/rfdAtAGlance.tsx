import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import type { RfdMeta } from '../lib/rfds'
import { RfdReferences } from './rfdReferences'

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
  rfd-paper
  relative
  -mt-14
  px-6
  py-6
  sm:px-8
  sm:py-7
  md:-mt-16
`

const Header = tiwi.div`
  flex
  items-center
  justify-between
  gap-3
`

const Heading = tiwi.h2`
  rfd-label
  rfd-ink
  flex
  items-center
  gap-3
  before:bg-accent
  before:w-7
  before:h-0.5
`

const Duration = tiwi.span`
  rfd-muted
  font-mono
  text-code-xs
  tabular-nums
`

const List = tiwi.dl`
  grid
  gap-5
  my-6
  md:grid-cols-3
  md:gap-0
`

const Field = tiwi.div`
  md:border-e
  md:border-line-1
  md:px-6
  md:first:ps-0
  md:last:pe-0
  md:last:border-e-0
  lg:px-8
`

const Term = tiwi.dt`
  text-base
  tracking-[-0.025em]
  font-semibold
`

const Value = tiwi.dd`
  rfd-muted
  mt-2
  text-[15px]
  leading-[1.6]
  text-pretty
  [overflow-wrap:anywhere]
`

const Sources = tiwi.div`
  border-t
  border-line-1
  pt-5
`

//
// Component.
//

export const RfdAtAGlance: FC<RfdAtAGlanceProps> = props => {
  const { rfd } = props
  const t = useTranslations()

  return (
    <Card aria-labelledby="rfd-glance">
      <Header>
        <Heading id="rfd-glance">{t('rfds.glance.label')}</Heading>
        <Duration>{t('rfds.readingMinutes', { minutes: rfd.readingMinutes })}</Duration>
      </Header>
      <List>
        <Field>
          <Term>{t('rfds.glance.tldr')}</Term>
          <Value>{rfd.tldr}</Value>
        </Field>
        <Field>
          <Term>{t('rfds.glance.whyItMatters')}</Term>
          <Value>{rfd.whyItMatters}</Value>
        </Field>
        <Field>
          <Term>{t('rfds.glance.keyTradeoff')}</Term>
          <Value>{rfd.keyTradeoff}</Value>
        </Field>
      </List>
      <Sources>
        <RfdReferences rfd={rfd} />
      </Sources>
    </Card>
  )
}
