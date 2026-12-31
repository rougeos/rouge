import type { FC } from "react";
import { Button, Section, SectionRow, Select } from "@rouge-kit/components";
import { plural, t } from "@rouge-kit/intl";
import type { SleepTimesController, Supply } from "./useSleepTimes.ts";

//
// Props.
//

export interface SleepSettingsProps {
  readonly hasBattery: boolean;
  readonly times: SleepTimesController;
}

//
// Style.
//

// Section and Select use the standard form spacing and control size.

//
// Component.
//

function duration(seconds: number) {
  if (seconds === 0) {
    return t`Never`;
  }
  if (seconds % 3600 === 0) {
    const hours = seconds / 3600;
    return t`${plural(hours, { one: "# Hour", other: "# Hours" })}`;
  }
  if (seconds % 60 === 0) {
    const minutes = seconds / 60;
    return t`${plural(minutes, { one: "# Minute", other: "# Minutes" })}`;
  }
  return t`${plural(seconds, { one: "# Second", other: "# Seconds" })}`;
}

export const SleepSettings: FC<SleepSettingsProps> = props => {
  const { hasBattery, times } = props;
  const { state, check, change } = times;
  const problem = state.status !== "pending" ? state.problem : undefined;
  const warning = problem === "unknown" ? t`The computer did not confirm the change.`
    : problem === "notSent" ? t`The change could not be sent.`
    : problem === "failed" ? t`The sleep time could not be saved.`
    : undefined;

  if (state.status !== "ready" && state.status !== "pending") {
    return (
      <Section title={t`Sleep`} note={warning}>
        <SectionRow label={state.status === "unavailable" ? t`Sleep times unavailable` : t`Checking sleep times…`} testID="settings-sleep-status">
          {check && <Button testID="settings-sleep-check" onPress={check}>{t`Try Again`}</Button>}
        </SectionRow>
      </Section>
    );
  }

  const { battery, plugged, canEdit } = state.times;
  const supplies: Supply[] = hasBattery ? ["battery", "plugged"] : ["plugged"];
  const note = battery === 0 && plugged === 0 ? t`The computer is set to stay awake. Saved sleep times may be unavailable.`
    : canEdit ? t`Sleep times apply to everyone who uses this computer.`
    : t`Only an administrator can change sleep times.`;

  return (
    <>
      {supplies.map(supply => {
        const seconds = state.times[supply];
        const choices = supply === "battery" ? [300, 600, 900, 1800, 3600] : [300, 600, 900, 1800, 3600, 7200, 0];
        const values = choices.includes(seconds) ? choices : [seconds, ...choices];
        const options = values.map(n => ({ value: String(n), label: duration(n), isDisabled: !choices.includes(n) }));
        const testID = `settings-sleep-${supply}`;
        const isSaving = state.status === "pending" && state.supply === supply;

        return (
          <Section key={supply} title={supply === "battery" ? t`On Battery` : t`When Plugged In`}
            note={supply === "plugged" ? warning ?? note : undefined}>
            <SectionRow label={t`Sleep After`} isLabelOfControl={canEdit} value={canEdit ? undefined : duration(seconds)}
              detail={isSaving ? t`Saving…` : undefined} testID={`${testID}-row`}>
              {canEdit && (
                <Select key={seconds} label={supply === "battery" ? t`Sleep after on battery` : t`Sleep after when plugged in`}
                  options={options} value={String(seconds)} isDisabled={!change} testID={testID}
                  onChange={value => change?.(supply, Number(value))} />
              )}
            </SectionRow>
          </Section>
        );
      })}
    </>
  );
};
