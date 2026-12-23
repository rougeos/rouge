// "Update Apps Automatically" (T852): the one switch here whose value a service keeps, so the
// one that shows what may stand between a press and the saved value. The line under the title
// says it, in the description's place, and the row keeps its height. A switch is drawn only when
// there is a position to show: while a change is saved or checked it stands where it was put and
// takes no press; when nothing can be read there is none, and the person says On or Off.
import { useState, type FC } from "react";
import { Button, Row, Switch } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { Setting } from "./catalog.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { FormRow } from "./formRow.tsx";
import { strings } from "./strings.ts";
import { useSystem } from "./useSystem.ts";

//
// Props.
//

interface AppUpdatesRowProps {
  readonly setting: Setting;
  readonly isOn: boolean;
  readonly isFirst: boolean;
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
  unreadable: strings.appUpdatesUnreadable,
  unavailable: strings.appUpdatesUnavailable,
} as const;

export const AppUpdatesRow: FC<AppUpdatesRowProps> = props => {
  const { setting, isOn, isFirst, isMarked, testID, onChange } = props;
  const { appUpdates } = useSystem();
  // The prototype's service answers the first press, so that every state leads out of itself.
  const [hasAnswered, setHasAnswered] = useState(false);
  const state = hasAnswered ? "ready" : appUpdates;
  const choose = (value: boolean) => {
    onChange(setting.id, value);
    setHasAnswered(true);
  };

  return (
    <FormRow label={setting.title} description={LINES[state] ?? setting.description} isWarning={state === "refused" || state === "unreadable"} isFirst={isFirst} isMarked={isMarked} testID={testID}>
      {state === "unreadable" ? (
        <Choices role="none">
          <Button size="small" testID={`${testID}-off`} onPress={() => choose(false)}>{strings.turnOff}</Button>
          <Button size="small" testID={`${testID}-on`} onPress={() => choose(true)}>{strings.turnOn}</Button>
        </Choices>
      ) : null}
      {state === "unavailable" ? <Button size="small" testID={`${testID}-check`} onPress={() => setHasAnswered(true)}>{strings.checkAgain}</Button> : null}
      {state !== "unreadable" && state !== "unavailable" ? (
        <Switch label={setting.title} isChecked={isOn} isDisabled={state === "saving" || state === "checking"} size="small" testID={`${testID}-switch`} onChange={choose} />
      ) : null}
    </FormRow>
  );
};
