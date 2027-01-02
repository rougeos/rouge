import type { FC } from "react";
import { Section, SectionRow } from "@rouge-kit/components";
import { plural, select, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { AreaTile } from "./areaTile.tsx";
import { SleepSettings } from "./sleepSettings.tsx";
import type { BatteryStatusController } from "./useBatteryStatus.ts";
import type { SleepTimesController } from "./useSleepTimes.ts";

//
// Props.
//

export interface PowerPageProps {
  readonly battery: BatteryStatusController;
  readonly times: SleepTimesController;
  /** The tab shown; `all` where there are no tabs. */
  readonly part: "usage" | "health" | "sleep" | "all";
}

//
// Style.
//

const Track = tiwi.view`
  h-1.5
  rounded-full
  w-full
  overflow-hidden
  bg-fill-3
`;

const Charge = tiwi.view`
  h-full
  rounded-full
  bg-accent
`;

//
// Component.
//

export const PowerPage: FC<PowerPageProps> = props => {
  const { battery, times, part } = props;
  const info = battery.status === "battery" ? battery : undefined;
  const picture = <AreaTile area="power" />;
  const level = info?.level === undefined ? undefined : Math.round(info.level);
  const health = info?.health === undefined ? undefined : Math.round(info.health);
  const seconds = info?.state === "charging" ? info.timeToFull
    : info?.state === "discharging" ? info.timeToEmpty : undefined;
  // Battery time is an estimate. Show it to an hour, or to five minutes
  // under an hour, keeping a short remaining charge distinct.
  const minutes = seconds !== undefined ? Math.round(seconds / 300) * 5 : undefined;
  const hours = minutes !== undefined ? Math.round(minutes / 60) : undefined;
  const estimate = minutes === undefined || hours === undefined ? undefined
    : minutes === 0 ? t`Less than 5 minutes`
    : minutes < 60 ? t`About ${plural(minutes, { one: "# minute", other: "# minutes" })}`
    : t`About ${plural(hours, { one: "# hour", other: "# hours" })}`;
  const state = info?.state ?? "unknown";

  return (
    <>
      {(part === "usage" || part === "all") && <Section>
        {info ? (
          <SectionRow label={level === undefined ? t`Charge unknown` : t`${level}% Charged`} picture={picture}
            detail={t`${select(state, {
              charging: "Charging", discharging: "On battery", empty: "Empty", full: "Fully charged",
              notCharging: "Not charging", other: "Battery status unknown",
            })}`} isWide={level !== undefined} testID="settings-battery-status">
            {level !== undefined && (
              <Track role="none">
                <Charge role="none" style={{ w: `${level}%` }} />
              </Track>
            )}
          </SectionRow>
        ) : (
          <SectionRow label={battery.status === "noBattery" ? t`No battery detected`
            : battery.status === "noService" ? t`Battery service unavailable` : t`Battery status unknown`}
            picture={picture} testID="settings-battery-status" />
        )}
        {estimate !== undefined && (
          <SectionRow label={state === "charging" ? t`Time to Full` : t`Time Remaining`}
            value={estimate} testID="settings-battery-time" />
        )}
      </Section>}
      {(part === "health" || part === "all") && (health !== undefined || info?.chargeCycles !== undefined) && (
        <Section title={part === "all" ? t`Battery Health` : undefined}>
          {health !== undefined && <SectionRow label={t`Maximum Capacity`} value={t`${health}%`} testID="settings-battery-health" />}
          {info?.chargeCycles !== undefined && (
            <SectionRow label={t`Cycle Count`} value={String(info.chargeCycles)} testID="settings-battery-cycles" />
          )}
        </Section>
      )}
      {(part === "sleep" || part === "all") && <SleepSettings hasBattery={info !== undefined} times={times} />}
    </>
  );
};
