import type { FC } from "react";
import { Section, SectionRow } from "@rouge-kit/components";
import { formatDate, formatTime, languageTag, t, useLocale } from "@rouge-kit/intl";
import { useTime } from "./useTime.ts";

//
// Functions.
//

// `Intl` refuses a few of the system's names (`Factory`).
function zoneName(zone: string, language: string): string | undefined {
  try {
    return new Intl.DateTimeFormat(language, { timeZone: zone, timeZoneName: "long" })
      .formatToParts().find(part => part.type === "timeZoneName")?.value;
  } catch {
    return undefined;
  }
}

//
// Component.
//

// The date, the time and the zone as they are. The system refuses to set the zone (T2960), so
// there is no control: one goes into the zone's row when it does.
export const TimePage: FC = () => {
  const { now, zone, status } = useTime();
  const language = languageTag(useLocale().language);
  const known = status === "known" ? zone : undefined;
  const name = known !== undefined ? zoneName(known, language) : undefined;
  // The clock of this session, where the computer's zone is not one that can be written.
  const clockZone = name !== undefined ? known : undefined;

  return (
    <Section testID="settings-time">
      <SectionRow label={t`Date`} testID="settings-time-date"
        value={formatDate(now, { weekday: "long", month: "long", day: "numeric", year: "numeric" }, clockZone)} />
      <SectionRow label={t`Time`} testID="settings-time-clock" value={formatTime(now, clockZone)} />
      <SectionRow label={t`Time Zone`} testID="settings-time-zone" detail={name}
        value={known !== undefined ? known.split("/").at(-1)!.replaceAll("_", " ")
          : status === "notChosen" ? t`Not Chosen`
          : status === "noService" ? t`Unavailable`
          : t`Not Known`} />
    </Section>
  );
};
