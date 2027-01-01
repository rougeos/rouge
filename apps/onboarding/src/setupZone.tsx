import { useState, type FC } from "react";
import { globeClock } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { computer } from "@rouge-kit/system";
import { SetupPanel } from "./setupPanel.tsx";
import { useSetupZone } from "./useSetupZone.ts";
import { zoneChoice, type ZoneChoice } from "./computerAnswers.ts";
import { ZonePicker } from "./zonePicker.tsx";

//
// Props.
//

interface SetupZoneProps {
  readonly settings: typeof computer | undefined;
  readonly suggestion: string | undefined;
  readonly choice: ZoneChoice | undefined;
  readonly isLarge: boolean;
  readonly isStrong: boolean;
  readonly onChange: (choice: ZoneChoice) => void;
  readonly onBack: () => void;
  readonly onSaved: (choice: ZoneChoice) => void;
}

//
// Style.
//

// The six-row picker shares the same panel as Language and Wi-Fi.

//
// Component.
//

export const SetupZone: FC<SetupZoneProps> = (props) => {
  const { settings, suggestion, choice, isLarge, isStrong, onChange, onBack, onSaved } = props;
  const { status, zones, saved, isSaving, failure, retry, save } = useSetupZone(settings);
  const [isAwaitingPick, setAwaitingPick] = useState(false);
  const suggested = suggestion && zones.includes(suggestion) ? suggestion : undefined;
  const zone = saved ?? suggested;
  const value =
    choice && zones.includes(choice.zone) ? choice : zone ? zoneChoice(zone) : undefined;
  const needsRetry = status === "failed" || status === "unavailable";
  const notice =
    needsRetry || failure === "unavailable"
      ? t`These settings are unavailable. Try again in a moment.`
      : status === "loading"
        ? t`Checking time zones…`
        : failure
          ? t`The computer couldn’t confirm the time zone. Check your choice and try again.`
          : undefined;

  const confirm = async () => {
    if (value && (await save(value.zone))) {
      onSaved(value);
    }
  };

  return (
    <SetupPanel
      page="zone"
      icon={globeClock}
      title={t`Choose a time zone`}
      description={notice}
      isLarge={isLarge}
      isStrong={isStrong}
      isBusy={isSaving}
      isAwaitingContent={status !== "ready"}
      // Return in the search's results then picks the first of them (T3089).
      hasNoDefault={isAwaitingPick}
      onBack={onBack}
      action={needsRetry ? t`Try Again` : undefined}
      onContinue={needsRetry ? retry : status === "ready" && value ? confirm : undefined}
    >
      {status === "ready" && (
        <ZonePicker
          value={value}
          suggestion={suggested}
          zones={zones}
          isDisabled={isSaving}
          onChange={onChange}
          onAwaitingPickChange={setAwaitingPick}
        />
      )}
    </SetupPanel>
  );
};
