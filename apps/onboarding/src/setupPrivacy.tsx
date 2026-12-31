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
            isChecked={value.hasLocation}
            testID="setup-location"
            onChange={hasLocation => onChange({ ...value, hasLocation })}
          />
        </SectionRow>
        {!value.hasLocation ? (
          <SectionRow label={t`City or town`} isLabelOfControl>
            <TextInput
              label={t`City or town`}
              value={value.city}
              placeholder={t`Optional`}
              variant="row"
              spelling="off"
              testID="setup-place"
              onChange={city => onChange({ ...value, city, place: undefined })}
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
            isChecked={value.sharesUsage}
            testID="setup-usage"
            onChange={sharesUsage => onChange({ ...value, sharesUsage })}
          />
        </SectionRow>
        <SectionRow
          label={t`Send error reports`}
          detail={t`Help the Rouge team find and fix errors.`}
          isLabelOfControl
        >
          <Switch
            label={t`Send error reports`}
            isChecked={value.sharesErrors}
            testID="setup-errors"
            onChange={sharesErrors => onChange({ ...value, sharesErrors })}
          />
        </SectionRow>
      </Section>
    </SetupPanel>
  );
};
