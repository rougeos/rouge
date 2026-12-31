// One account watch for the whole program. Moving the panel to another display never restarts a save.
import { useLayoutEffect, useRef, useState } from "react";
import { controller, mayConfirm } from "@rouge-kit/react";
import { current, useSystemValue, type Accounts, type AccountsService } from "@rouge-kit/system";
import { finishPersonalSetup, type PersonalSetupResult } from "./finishPersonalSetup.ts";

//
// Types.
//

export interface PersonalSetupController {
  /** Only false lets the program fade out over the desktop. */
  readonly isDue: boolean | undefined;
  readonly isFinishing: boolean;
  readonly failure: Exclude<PersonalSetupResult, "done"> | undefined;
  readonly finish: (() => void) | undefined;
}

//
// Controller.
//

export const usePersonalSetup = controller(function usePersonalSetup(
  accounts: Accounts, service: Pick<AccountsService, "change">, areChoicesSaved: boolean,
): PersonalSetupController {
  const list = useSystemValue(accounts.list);
  const own = list.kind === "value" && list.value.own.isSignedIn ? list.value.own : undefined;
  const [shown, setShown] = useState<{ id: string; revision: number }>();
  const [failure, setFailure] = useState<PersonalSetupController["failure"]>();
  const [isFinishing, setFinishing] = useState(false);
  const request = useRef<AbortController | undefined>(undefined);

  // A lost reply can be followed by a later change in the list. Do not mistake an unreadable
  // file, an older copy or a different account for a finished setup.
  useLayoutEffect(() => {
    if (own?.isPersonalSetupDue && (!shown || (shown.id === own.id && own.revision > shown.revision))) {
      setShown({ id: own.id, revision: own.revision });
    }
  }, [own, shown]);
  const isStale = shown && own && (shown.id !== own.id || own.revision < shown.revision
    || (own.revision === shown.revision && !own.isPersonalSetupDue));
  const isDue = isStale ? undefined : own?.isPersonalSetupDue;

  useLayoutEffect(() => {
    setFinishing(false);
    setFailure(undefined);
    return () => {
      request.current?.abort();
      request.current = undefined;
    };
  }, [accounts, service, areChoicesSaved]);

  const finish = async () => {
    if (!mayConfirm() || !own || request.current || current(accounts.list) !== list) {
      return;
    }
    const call = new AbortController();
    request.current = call;
    setFinishing(true);
    setFailure(undefined);
    const end = await finishPersonalSetup(own, accounts, service, call.signal);
    if (!call.signal.aborted) {
      request.current = undefined;
      setFinishing(false);
      setFailure(end === "done" ? undefined : end);
    }
  };

  return {
    isDue, isFinishing,
    failure: isDue === false ? undefined : failure,
    finish: isDue && areChoicesSaved && !isFinishing && own?.may.includes("change") ? finish : undefined,
  };
});
