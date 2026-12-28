import type { FC } from 'react'
import tiwi from 'tiwi'
import { useHelpTranslations } from '../../i18n/messages/help'

//
// Props.
//

interface ScreenOverviewGridProps {
  readonly heading: string
  readonly helpPath: string
}

//
// Style.
//

const Wrapper = tiwi.div`
  space-y-4
`

const Heading = tiwi.h2`
  text-xl
  font-semibold
  text-primary
`

const Grid = tiwi.div`
  grid
  gap-4
  sm:grid-cols-2
`

const ScreenCard = tiwi.article`
  flex
  flex-col
  justify-between
  gap-4
  rounded-2xl
  border
  border-line-0
  bg-surface-2
  p-5
`

const CardContent = tiwi.div`
  space-y-2.5
`

const ScreenTitle = tiwi.h3`
  text-base
  font-semibold
  text-primary
`

const ScreenDescription = tiwi.p`
  text-sm
  leading-relaxed
  text-secondary
`

const ActionLink = tiwi.a`
  inline-flex
  min-h-11
  items-center
  justify-center
  self-start
  rounded-lg
  border
  border-line-1
  bg-surface-1
  px-4
  py-2.5
  text-sm
  font-medium
  text-primary
  transition-colors
  hover:bg-fill-2

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

//
// Component.
//

export const ScreenOverviewGrid: FC<ScreenOverviewGridProps> = props => {
  const { heading, helpPath } = props
  const t = useHelpTranslations()

  return (
    <Wrapper>
      <Heading>{heading}</Heading>

      <Grid>
        <ScreenCard>
          <CardContent>
            <ScreenTitle>{t('help.summary.screen.cannotStart')}</ScreenTitle>
            <ScreenDescription>{t('help.empty.cannotStartSummary')}</ScreenDescription>
          </CardContent>

          <ActionLink href={`${helpPath}?code=A`}>{t('help.empty.cannotStartLink')}</ActionLink>
        </ScreenCard>

        <ScreenCard>
          <CardContent>
            <ScreenTitle>{t('help.summary.screen.installation')}</ScreenTitle>
            <ScreenDescription>{t('help.empty.installationSummary')}</ScreenDescription>
          </CardContent>

          <ActionLink href={`${helpPath}?code=E`}>{t('help.empty.installationLink')}</ActionLink>
        </ScreenCard>
      </Grid>
    </Wrapper>
  )
}
