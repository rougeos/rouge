// The moment, ticking by the minute while somebody reads it, and the computer's time zone.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { computer, onMinute, useSystemValue } from "@rouge-kit/system";

export interface TimeController {
  readonly now: Date;
  /** The zone the computer goes by; undefined while it is not known. */
  readonly zone: string | undefined;
  /** `notChosen`: the computer runs in UTC and nobody has chosen a zone. */
  readonly status: "unknown" | "noService" | "known" | "notChosen";
}

export const useTime = controller(function useTime(): TimeController {
  const reading = useSystemValue(computer.timeZone);
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    setNow(new Date());
    return onMinute(() => setNow(new Date()));
  }, []);
  const zone = reading.kind === "value" ? reading.value.inForce : undefined;
  const status = reading.kind !== "value" ? reading.kind
    : zone === undefined ? "unknown"
    : zone === "UTC" && reading.value.kept.kind === "unanswered" ? "notChosen"
    : "known";
  return { now, zone, status };
});
