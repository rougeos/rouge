import type { FC } from 'react'
import tiwi from 'tiwi'
import { useHelpTranslations } from '../../i18n/messages/help'
import type { RecoveryScreen } from '../../lib/recoveryCodes'

//
// Props.
//

interface CodeSummaryCardProps {
  readonly normalizedCode: string
  readonly version: string | undefined
  readonly screen: RecoveryScreen
}

//
// Style.
//

const Stack = tiwi.div`
  space-y-4
`

const MetaCard = tiwi.dl`
  grid
  gap-4
  rounded-2xl
  border
  border-line-0
  bg-surface-2
  p-4
  sm:p-5

  ${{
    columns: {
      two: `
        sm:grid-cols-2
      `,
      three: `
        sm:grid-cols-3
      `,
    },
  }}
`

const MetaItem = tiwi.div`
  min-w-0
  space-y-1
`

const MetaTerm = tiwi.dt`
  text-xs
  font-medium
  text-secondary
`

const CodeValue = tiwi.dd`
  break-all
  font-mono
  text-sm
  font-semibold
  text-primary
`

const ScreenValue = tiwi.dd`
  text-sm
  font-medium
  text-primary
`

const ReassuranceBox = tiwi.div`
  flex
  items-start
  gap-3
  rounded-2xl
  border
  border-line-1
  bg-surface-2
  p-4
  sm:p-5
`

const PositiveDot = tiwi.span`
  mt-1.5
  h-2.5
  w-2.5
  shrink-0
  rounded-full
  bg-positive
`

const ReassuranceText = tiwi.div`
  space-y-1
`

const ReassuranceHeading = tiwi.p`
  text-sm
  font-semibold
  text-primary
`

const ReassuranceDetail = tiwi.p`
  text-sm
  leading-relaxed
  text-secondary
`

//
// Component.
//

export const CodeSummaryCard: FC<CodeSummaryCardProps> = props => {
  const { normalizedCode, version, screen } = props
  const t = useHelpTranslations()

  const screenLabel =
    screen === 'installation'
      ? t('help.summary.screen.installation')
      : t('help.summary.screen.cannotStart')

  return (
    <Stack>
      <MetaCard $columns={version !== undefined ? 'three' : 'two'}>
        <MetaItem>
          <MetaTerm>{t('help.summary.codeLabel')}</MetaTerm>
          <CodeValue>{normalizedCode}</CodeValue>
        </MetaItem>

        {version !== undefined ? (
          <MetaItem>
            <MetaTerm>{t('help.summary.versionLabel')}</MetaTerm>
            <CodeValue>{version}</CodeValue>
          </MetaItem>
        ) : undefined}

        <MetaItem>
          <MetaTerm>{t('help.summary.screenLabel')}</MetaTerm>
          <ScreenValue>{screenLabel}</ScreenValue>
        </MetaItem>
      </MetaCard>

      {screen === 'cannot-start' ? (
        <ReassuranceBox>
          <PositiveDot aria-hidden="true" />
          <ReassuranceText>
            <ReassuranceHeading>{t('help.reassurance.nothingDeleted')}</ReassuranceHeading>
            <ReassuranceDetail>{t('help.reassurance.detail')}</ReassuranceDetail>
          </ReassuranceText>
        </ReassuranceBox>
      ) : undefined}
    </Stack>
  )
}
