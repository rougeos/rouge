import type { FC } from "react";
import { Section, SectionRow, Switch, TextInput } from "@rouge-kit/components";
import { lockKeyhole } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { SetupPanel } from "./setupPanel.tsx";
import type { PrivacyDraft } from "./privacyAnswers.ts";

//
// Props.
//

interface SetupPrivacyProps {
  readonly value: PrivacyDraft;
  readonly isLarge: boolean;
  readonly isStrong: boolean;
  readonly onChange: (value: PrivacyDraft) => void;
  readonly onBack: () => void;
  readonly onContinue: () => void;
}

//
// Style.
//

// SectionRow supplies the standard settings layout.

//
// Component.
//

export const SetupPrivacy: FC<SetupPrivacyProps> = props => {
  const { value, isLarge, isStrong, onChange, onBack, onContinue } = props;

  return (
    <SetupPanel
      page="privacy"
      icon={lockKeyhole}
      title={t`Privacy`}
      description={t`Choose what to share. You can turn everything off.`}
      isLarge={isLarge}
      isStrong={isStrong}
      onBack={onBack}
      onContinue={onContinue}
    >
      <Section>
        <SectionRow
          label={t`Location services`}
          detail={t`Rouge sends data to its servers to estimate your location.`}
          isLabelOfControl
        >
          <Switch
            label={t`Location services`}
            isChecked={value.isLocationOn}
            testID="setup-location"
            onChange={isLocationOn => onChange({ ...value, isLocationOn })}
          />
        </SectionRow>
        {!value.isLocationOn ? (
          <SectionRow label={t`City or town`} isLabelOfControl>
            <TextInput
              label={t`City or town`}
              value={value.cityName}
              placeholder={t`Optional`}
              variant="row"
              spelling="off"
              testID="setup-place"
              onChange={cityName => onChange({ ...value, cityName, place: undefined })}
            />
          </SectionRow>
        ) : undefined}
        <SectionRow
          label={t`Share usage data`}
          detail={t`Help the Rouge team understand which features people use.`}
          isLabelOfControl
        >
          <Switch
            label={t`Share usage data`}
            isChecked={value.isUsageDataOn}
            testID="setup-usage"
            onChange={isUsageDataOn => onChange({ ...value, isUsageDataOn })}
          />
        </SectionRow>
        <SectionRow
          label={t`Send error reports`}
          detail={t`Help the Rouge team find and fix errors.`}
          isLabelOfControl
        >
          <Switch
            label={t`Send error reports`}
            isChecked={value.areErrorReportsOn}
            testID="setup-errors"
            onChange={areErrorReportsOn => onChange({ ...value, areErrorReportsOn })}
          />
        </SectionRow>
      </Section>
    </SetupPanel>
  );
};
