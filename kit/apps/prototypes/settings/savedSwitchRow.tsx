// A switch whose value a service keeps ("Update Apps Automatically", T852; "Check for Sign-In Pages",
// T2159), so one that shows what may stand between a press and the saved value. The line under the title
// says it, in the description's place, and the row keeps its height. A switch is drawn only when
// there is a position to show: while a change is saved or checked it stands where it was put and
// takes no press; when nothing can be read there is none, and the person says On or Off.
import type { FC } from "react";
import { Button, Row, SectionRow, Switch } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { Setting } from "./catalog.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { strings } from "./strings.ts";
import type { AppUpdatesState } from "./useSystem.ts";

//
// Props.
//

interface SavedSwitchRowProps {
  readonly setting: Setting;
  readonly isOn: boolean;
  readonly state: AppUpdatesState;
  /** What it says when the saved value cannot be read. */
  readonly unreadable: string;
  readonly isMarked: boolean;
  readonly testID: string;
  readonly onChange: (id: string, value: SettingValue) => void;
}

//
// Style.
//

const Choices = tiwi(Row)`
  items-center
  gap-2
`;

//
// Component.
//

const LINES = {
  ready: undefined,
  saving: strings.saving,
  refused: strings.notSaved,
  checking: strings.checkingSaved,
  unavailable: strings.appUpdatesUnavailable,
} as const;

export const SavedSwitchRow: FC<SavedSwitchRowProps> = props => {
  const { setting, isOn, state, unreadable, isMarked, testID, onChange } = props;
  const answer = () => onChange(`${setting.id}.answered`, true);
  const choose = (value: boolean) => {
    onChange(setting.id, value);
    answer();
  };

  return (
    <SectionRow label={setting.title} detail={state === "unreadable" ? unreadable : LINES[state] ?? setting.description} isWarning={state === "refused" || state === "unreadable"} isLabelOfControl={state !== "unreadable" && state !== "unavailable"} isMarked={isMarked} testID={testID}>
      {state === "unreadable" ? (
        <Choices role="none">
          <Button testID={`${testID}-off`} onPress={() => choose(false)}>{strings.turnOff}</Button>
          <Button testID={`${testID}-on`} onPress={() => choose(true)}>{strings.turnOn}</Button>
        </Choices>
      ) : null}
      {state === "unavailable" ? <Button testID={`${testID}-check`} onPress={answer}>{strings.checkAgain}</Button> : null}
      {state !== "unreadable" && state !== "unavailable" ? (
        <Switch label={setting.title} isChecked={isOn} isDisabled={state === "saving" || state === "checking"} testID={`${testID}-switch`} onChange={choose} />
      ) : null}
    </SectionRow>
  );
};
