import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useHelpTranslations } from '../../i18n/messages/help'
import type { RecoveryScreen } from '../../lib/recoveryCodes'

//
// Types.
//

interface RecoveryStep {
  readonly number: number
  readonly action: string
  readonly detail: string
}

//
// Props.
//

interface RecoveryStepsListProps {
  readonly screen: RecoveryScreen
}

//
// Style.
//

const Wrapper = tiwi.div`
  space-y-4
`

const HeadingGroup = tiwi.div`
  space-y-1.5
`

const Heading = tiwi.h2`
  text-xl
  font-semibold
  text-primary
`

const KeyboardHint = tiwi.p`
  text-sm
  leading-relaxed
  text-secondary
`

const StepList = tiwi.ol`
  space-y-3
`

const StepItem = tiwi.li`
  flex
  items-start
  gap-3.5
  rounded-2xl
  border
  border-line-0
  bg-surface-2
  p-4
  sm:p-5
`

const StepNumber = tiwi.span`
  inline-flex
  h-7
  w-7
  shrink-0
  items-center
  justify-center
  rounded-full
  bg-fill-2
  font-mono
  text-xs
  font-semibold
  tabular-nums
  text-primary
`

const StepBody = tiwi.div`
  min-w-0
  space-y-1.5
`

const StepAction = tiwi.h3`
  text-base
  font-semibold
  text-primary
`

const StepDetail = tiwi.p`
  text-sm
  leading-relaxed
  text-secondary
`

//
// Component.
//

export const RecoveryStepsList: FC<RecoveryStepsListProps> = props => {
  const { screen } = props
  const t = useHelpTranslations()

  const steps: readonly RecoveryStep[] =
    screen === 'installation'
      ? [
          {
            number: 1,
            action: t('help.steps.installation.step1.action'),
            detail: t('help.steps.installation.step1.detail', { brand: BRAND.name }),
          },
          {
            number: 2,
            action: t('help.steps.installation.step2.action'),
            detail: t('help.steps.installation.step2.detail'),
          },
          {
            number: 3,
            action: t('help.steps.installation.step3.action'),
            detail: t('help.steps.installation.step3.detail'),
          },
        ]
      : [
          {
            number: 1,
            action: t('help.steps.cannotStart.step1.action'),
            detail: t('help.steps.cannotStart.step1.detail'),
          },
          {
            number: 2,
            action: t('help.steps.cannotStart.step2.action'),
            detail: t('help.steps.cannotStart.step2.detail'),
          },
          {
            number: 3,
            action: t('help.steps.cannotStart.step3.action'),
            detail: t('help.steps.cannotStart.step3.detail'),
          },
        ]

  return (
    <Wrapper>
      <HeadingGroup>
        <Heading>{t('help.steps.title')}</Heading>
        <KeyboardHint>{t('help.steps.keyboardHint')}</KeyboardHint>
      </HeadingGroup>

      <StepList>
        {steps.map(step => (
          <StepItem key={step.number}>
            <StepNumber aria-hidden="true">{step.number}</StepNumber>
            <StepBody>
              <StepAction>{step.action}</StepAction>
              <StepDetail>{step.detail}</StepDetail>
            </StepBody>
          </StepItem>
        ))}
      </StepList>
    </Wrapper>
  )
}
