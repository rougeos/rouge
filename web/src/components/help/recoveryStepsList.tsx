import type {FC} from "react";
import tiwi from "tiwi";
import {BRAND} from "../../brand";
import {useHelpTranslations} from "../../i18n/messages/help";
import type {RecoveryScreen} from "../../lib/recoveryCodes";

//
// Types.
//

interface RecoveryStep {
  readonly number: number;
  readonly action: string;
  readonly detail: string;
}

//
// Props.
//

interface RecoveryStepsListProps {
  readonly screen: RecoveryScreen;
}

//
// Style.
//

const Wrapper = tiwi.div`
  space-y-4
`;

const HeadingGroup = tiwi.div`
  space-y-1.5
`;

const Heading = tiwi.h2`
  text-primary
  text-xl
  font-semibold
`;

const KeyboardHint = tiwi.p`
  text-secondary
  text-sm
  leading-relaxed
`;

const StepList = tiwi.ol`
  space-y-3
`;

const StepItem = tiwi.li`
  border-line-0
  bg-surface-2
  flex
  items-start
  gap-3.5
  rounded-2xl
  border
  p-4
  sm:p-5
`;

const StepNumber = tiwi.span`
  bg-fill-2
  text-primary
  inline-flex
  h-7
  w-7
  shrink-0
  items-center
  justify-center
  rounded-full
  font-mono
  text-xs
  font-semibold
  tabular-nums
`;

const StepBody = tiwi.div`
  min-w-0
  space-y-1.5
`;

const StepAction = tiwi.h3`
  text-primary
  text-base
  font-semibold
`;

const StepDetail = tiwi.p`
  text-secondary
  text-sm
  leading-relaxed
`;

//
// Component.
//

export const RecoveryStepsList: FC<RecoveryStepsListProps> = props => {
  const {screen} = props;
  const t = useHelpTranslations();

  const steps: readonly RecoveryStep[] =
    screen === "installation"
      ? [
          {
            number: 1,
            action: t("help.steps.installation.step1.action"),
            detail: t("help.steps.installation.step1.detail", {
              brand: BRAND.name,
            }),
          },
          {
            number: 2,
            action: t("help.steps.installation.step2.action"),
            detail: t("help.steps.installation.step2.detail"),
          },
          {
            number: 3,
            action: t("help.steps.installation.step3.action"),
            detail: t("help.steps.installation.step3.detail"),
          },
        ]
      : [
          {
            number: 1,
            action: t("help.steps.cannotStart.step1.action"),
            detail: t("help.steps.cannotStart.step1.detail"),
          },
          {
            number: 2,
            action: t("help.steps.cannotStart.step2.action"),
            detail: t("help.steps.cannotStart.step2.detail"),
          },
          {
            number: 3,
            action: t("help.steps.cannotStart.step3.action"),
            detail: t("help.steps.cannotStart.step3.detail"),
          },
        ];

  return (
    <Wrapper>
      <HeadingGroup>
        <Heading>{t("help.steps.title")}</Heading>
        <KeyboardHint>{t("help.steps.keyboardHint")}</KeyboardHint>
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
  );
};
