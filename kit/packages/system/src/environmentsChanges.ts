// The environments' service says when what it answers has changed (T3129): `Watch`, one answer as one
// begins to listen and one after each change, which says only "read again". It is for an app in a
// sandbox, which does not see the service's `requests` file (environmentsList.ts). One connection for
// all that follow in the process: opened for the first, closed as the last one leaves. Nothing is
// asked on a timer while it holds; one that ends is opened again after a growing pause
// (followAlways.ts).
//
// It is not asked again where the service has no such method (an older image), where the app may not
// call it, or where there is no service at the first try. The last is tried again once a reading has
// shown that there is one after all.
import { followAlways } from "./followAlways.ts";
import type { Clock } from "./retry.ts";
import type { ServiceMethod, ServiceResult } from "./serviceCall.ts";

export interface Changes {
  /** Calls `onChange` at each answer, until the returned function is called. */
  readonly join: (onChange: () => void) => () => void;
  /** A reading was answered: where there was no service before, it is asked now. */
  readonly found: () => void;
}

const isNotKnown = (result: ServiceResult<unknown>) =>
  result.kind === "failed" && /\.(MethodNotFound|InterfaceNotFound)$/.test(result.error);

export function changesOf(watch: ServiceMethod<Record<string, never>, null>, clock: Clock): Changes {
  const followers = new Set<() => void>();
  let stop: (() => void) | undefined;
  /** There was no service to ask, and it is not tried again by itself. */
  let isAbsent = false;
  const open = () => {
    let hasAnswered = false;
    isAbsent = false;
    stop = followAlways(watch, {
      name: "environments.changes",
      clock,
      onValue: () => {
        hasAnswered = true;
        for (const onChange of [...followers]) onChange();
      },
      onLost: () => {},
      onNoService: () => {},
      onUnknown: () => {},
      isFinal: (result) => {
        isAbsent = !hasAnswered && result.kind === "notSent" && result.reason === "noService";
        return isAbsent || isNotKnown(result) || (result.kind === "notSent" && result.reason === "notAllowed");
      },
    });
  };
  const close = () => {
    stop?.();
    stop = undefined;
  };
  return {
    join: (onChange) => {
      followers.add(onChange);
      if (stop === undefined) open();
      return () => {
        if (followers.delete(onChange) && followers.size === 0) close();
      };
    },
    found: () => {
      if (!isAbsent || followers.size === 0) return;
      close();
      open();
    },
  };
}
