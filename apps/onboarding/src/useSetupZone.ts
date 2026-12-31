import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { controller, mayConfirm } from "@rouge-kit/react";
import {
  current,
  useSystemValue,
  write,
  type computer,
  type Remembered,
  type SystemValue,
} from "@rouge-kit/system";
import type { SaveFailure } from "./computerAnswers.ts";

//
// Types.
//

export interface SetupZoneController {
  readonly status: "loading" | "ready" | "failed" | "unavailable";
  readonly zones: readonly string[];
  readonly saved: string | undefined;
  readonly isSaving: boolean;
  readonly failure: SaveFailure | undefined;
  readonly retry: () => void;
  readonly save: (zone: string) => Promise<boolean> | undefined;
}

//
// Controller.
//

function confirmed(reading: SystemValue<Remembered<string>>) {
  const answer = reading.kind === "value" ? reading.value : undefined;
  return answer?.kept.kind === "answered" && answer.kept.value === answer.inForce
    ? answer.kept.value
    : undefined;
}

export const useSetupZone = controller(function useSetupZone(
  settings: typeof computer | undefined,
): SetupZoneController {
  const [isRetrying, setRetrying] = useState(false);
  const reading = useSystemValue(settings?.timeZone);
  const list = useSystemValue(isRetrying ? undefined : settings?.timeZones);
  // The computer can report UTC without having kept any choice. Only Etc/UTC can be chosen.
  const zones = useMemo(
    () =>
      list.kind === "value" && list.value.kind === "listed"
        ? list.value.zones.filter((zone) => zone !== "UTC")
        : [],
    [list],
  );
  const saved = confirmed(reading);
  const kept = reading.kind === "value" ? reading.value.kept : undefined;
  const status =
    !settings || list.kind === "noService" || reading.kind === "noService"
      ? "unavailable"
      : list.kind === "value" && !zones.length
        ? "failed"
        : !kept || kept.kind === "unknown" || list.kind === "unknown"
          ? "loading"
          : kept.kind === "answered" && kept.value === undefined
            ? "failed"
            : "ready";
  const [failure, setFailure] = useState<SaveFailure>();
  const [isSaving, setSaving] = useState(false);
  const pending = useRef<symbol | undefined>(undefined);
  const active = useRef<SetupZoneController["save"] | undefined>(undefined);

  // One render without the on-demand list lets the next subscription ask again.
  useEffect(() => {
    if (isRetrying) {
      setRetrying(false);
    }
  }, [isRetrying]);

  useLayoutEffect(() => {
    setFailure(undefined);
    setSaving(false);
    return () => {
      pending.current = undefined;
    };
  }, [settings]);

  const retry = () => {
    if (
      active.current === save &&
      !pending.current &&
      (status === "failed" || status === "unavailable")
    ) {
      setRetrying(true);
      setFailure(undefined);
    }
  };
  const save = (zone: string) => {
    if (
      !mayConfirm() ||
      active.current !== save ||
      !settings ||
      pending.current ||
      status !== "ready" ||
      !zones.includes(zone) ||
      current(settings.timeZones) !== list ||
      current(settings.timeZone) !== reading
    ) {
      return undefined;
    }
    const request = Symbol();
    pending.current = request;
    setFailure(undefined);
    setSaving(true);
    const result =
      saved === zone ? Promise.resolve({ kind: "done" } as const) : write(settings.timeZone, zone);
    return result
      .catch(() => ({ kind: "unknown" }) as const)
      .then((answer) => {
        if (pending.current !== request) {
          return false;
        }
        pending.current = undefined;
        setSaving(false);
        const latest = current(settings.timeZones);
        if (
          answer.kind === "done" &&
          latest.kind === "value" &&
          latest.value.kind === "listed" &&
          latest.value.zones.includes(zone) &&
          confirmed(current(settings.timeZone)) === zone
        ) {
          return true;
        }
        setFailure(
          answer.kind === "done" || answer.kind === "unknown"
            ? "unknown"
            : answer.kind === "notKept" || answer.kind === "refused"
              ? answer.kind
              : "unavailable",
        );
        return false;
      });
  };

  useLayoutEffect(() => {
    active.current = save;
    return () => {
      active.current = undefined;
    };
  });
  return {
    status,
    zones,
    saved: saved && zones.includes(saved) ? saved : undefined,
    isSaving,
    failure,
    retry,
    save,
  };
});
