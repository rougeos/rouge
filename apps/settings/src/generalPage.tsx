import type { FC } from "react";
import { Section, SectionRow, Switch } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import type { appReopening } from "@rouge-kit/system";
import { useReopening } from "./useReopening.ts";

//
// Props.
//

export interface GeneralPageProps {
  readonly reopeningSettings: typeof appReopening.settings;
}

//
// Component.
//

export const GeneralPage: FC<GeneralPageProps> = props => {
  const { reopeningSettings } = props;
  const { isOn, isUnavailable, refusal, onChange } = useReopening(reopeningSettings);
  const note = refusal ? t`The setting could not be saved.`
    : isUnavailable ? t`This setting is not available.`
    : isOn === false ? t`Signing in shows an empty desktop.`
    : t`The apps you had open come back, with their windows where they were. Hold Shift while signing in to leave them closed once.`;

  return (
    <Section title={t`Apps`} note={note} isStatus={!!refusal}>
      <SectionRow label={t`Open Apps Again When You Sign In`} isLabelOfControl testID="settings-reopen-row">
        <Switch label={t`Open Apps Again When You Sign In`} isChecked={isOn ?? false} isDisabled={!onChange} testID="settings-reopen" onChange={onChange} />
      </SectionRow>
    </Section>
  );
};
