// The battery on the canvas (T2223): the bar's item with its menu open, in the states of
// design/status-items.md, section 4.3. Over fakes of its two controllers, with made-up figures.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { useBattery, type KnownBattery } from "@rouge-kit/shell-db/battery";
import { useSettingsRow } from "@rouge-kit/shell-controls/useSettingsRow";
import { tiwi } from "@rouge-kit/style";
import { BatteryStatus } from "./batteryStatus.tsx";

//
// Constants.
//

const ON_BATTERY: KnownBattery = { percentage: 82, state: "discharging", timeToEmpty: 5 * 3600 + 10 * 60, timeToFull: undefined };

//
// Props.
//

interface CaseProps {
  readonly battery: KnownBattery;
}

//
// Style.
//

// The bar's black, with the item at its end, and room below for its menu.
const Screen = tiwi.view`
  flex
  flex-row
  justify-end
  items-start
  w-[360px]
  h-[220px]
  px-4
  bg-black
`;

//
// Component.
//

const Case: FC<CaseProps> = props => {
  const { battery } = props;
  return (
    <Preview>
      <Fakes fakes={[fake(useBattery, () => ({ battery })), fake(useSettingsRow, () => ({ isOffered: true, open: () => undefined }))]}>
        <Screen role="none">
          <BatteryStatus isMenuInitiallyOpen />
        </Screen>
      </Fakes>
    </Preview>
  );
};

//
// Entries.
//

const OPTIONS = { group: "Desktop/Battery", size: [408, 268] as [number, number], padding: 24, background: "sunken" as const };

export const OnBattery = entry("On battery", () => <Case battery={ON_BATTERY} />, OPTIONS);

export const NoEstimate = entry("On battery, no time given", () => <Case battery={{ ...ON_BATTERY, timeToEmpty: undefined }} />, OPTIONS);

export const Charging = entry("Charging", () => <Case battery={{ percentage: 46, state: "charging", timeToEmpty: undefined, timeToFull: 2 * 3600 }} />, OPTIONS);

export const Full = entry("Full", () => <Case battery={{ percentage: 100, state: "full", timeToEmpty: undefined, timeToFull: undefined }} />, OPTIONS);
