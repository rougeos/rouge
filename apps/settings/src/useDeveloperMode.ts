import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { controller, mayConfirm, usePassword, type Password } from "@rouge-kit/react";
import {
  current, useSystemValue, type AccountChange, type Accounts, type AccountsService, type OwnAccount,
} from "@rouge-kit/system";

export interface DeveloperModeController {
  readonly isOn: boolean | undefined;
  readonly isConfirming: boolean;
  readonly isPending: boolean;
  readonly canChange: boolean;
  readonly password: Password;
  readonly seconds: number;
  readonly result: AccountChange | undefined;
  readonly onChange: () => void;
  readonly onCancel: () => void;
  readonly onSubmit: () => void;
  readonly onRefresh: () => void;
}

function canEdit(own: OwnAccount) {
  return own.isSignedIn === true && own.isAdministrator && own.may.includes("setDevMode")
    && own.hasDevMode !== undefined;
}

// The window keeps the request across visits. A confirmation and its protected
// field belong to just one visit and the exact account change on offer.
export const useDeveloperMode = controller(function useDeveloperMode(
  accounts: Accounts, service: Pick<AccountsService, "turnOnDevMode" | "turnOffDevMode">, isOpen = true,
): DeveloperModeController {
  const list = useSystemValue(accounts.list);
  const own = list.kind === "value" && canEdit(list.value.own) ? list.value.own : undefined;
  const isOn = own?.hasDevMode;
  const [confirmation, setConfirmation] = useState<OwnAccount>();
  const [answer, setAnswer] = useState<{ own: OwnAccount; result: AccountChange }>();
  const [isPending, setIsPending] = useState(false);
  const [seconds, setSeconds] = useState(0);
  const until = useRef(0);
  const request = useRef<AbortController | undefined>(undefined);
  const active = useRef<(() => void) | undefined>(undefined);
  const password = usePassword({ onExpire: () => setConfirmation(undefined) });
  const isConfirming = isOpen && !!own && confirmation?.id === own.id
    && confirmation.revision === own.revision && confirmation.hasDevMode === isOn;
  const result = own && answer?.own.id === own.id && answer.own.revision === own.revision
    && answer.own.hasDevMode === isOn ? answer.result : undefined;
  const needsRefresh = result?.kind === "notKnown" || result?.kind === "done";
  const canChange = isOpen && !!own && !isPending && !needsRefresh && (isOn === true || seconds === 0);

  useLayoutEffect(() => {
    setIsPending(false);
    setAnswer(undefined);
    setSeconds(0);
    return () => {
      request.current?.abort();
      request.current = undefined;
    };
  }, [accounts.list, service]);

  useLayoutEffect(() => {
    setConfirmation(undefined);
    password.clear();
  }, [accounts.list, service, own?.id, own?.revision, isOn, isOpen, password]);

  useEffect(() => {
    if (seconds > 0) {
      const timer = setTimeout(() => {
        const left = Math.ceil((until.current - Date.now()) / 1000);
        setSeconds(Math.max(0, Math.min(seconds - 1, left)));
      }, 1000);
      return () => clearTimeout(timer);
    }
  }, [seconds]);

  const onChange = () => {
    if (canChange && !isConfirming && active.current === onSubmit && current(accounts.list) === list) {
      setAnswer(undefined);
      setConfirmation(own);
    }
  };

  const onCancel = () => {
    // Once sent, Hide dismisses only the dialog. The window keeps waiting.
    if (isConfirming && active.current === onSubmit) {
      active.current = undefined;
      password.clear();
      setConfirmation(undefined);
    }
  };

  // Only a newer reading can settle a successful call. A lost reply with
  // the old revision stays visible until the person explicitly checks again.
  const onRefresh = async () => {
    if (!needsRefresh || !own || isPending || request.current || active.current !== onSubmit) {
      return;
    }
    const call = new AbortController();
    request.current = call;
    setIsPending(true);
    const reading = await accounts.read().catch(() => undefined);
    if (call.signal.aborted) {
      return;
    }
    if (result.kind === "notKnown" && reading?.kind === "value" && reading.value.own.id === own.id
      && reading.value.own.revision >= own.revision) {
      setAnswer(undefined);
    }
    request.current = undefined;
    setIsPending(false);
  };

  const onSubmit = async () => {
    if (!mayConfirm() || !canChange || !own || !isConfirming || active.current !== onSubmit
      || current(accounts.list) !== list || request.current || (!isOn && password.isEmpty)) {
      return;
    }
    active.current = undefined;
    const call = new AbortController();
    request.current = call;
    setIsPending(true);
    // Keep the protected field mounted until Kit has taken the password.
    const revision = own.revision;
    let end: AccountChange;
    try {
      end = isOn
        ? await service.turnOffDevMode({ revision }, { signal: call.signal })
        : await service.turnOnDevMode({ revision, password }, { signal: call.signal });
    } catch {
      end = { kind: "notKnown" };
    }
    if (call.signal.aborted) {
      return;
    }
    password.clear();
    setConfirmation(undefined);
    if (end.kind === "refused") {
      if ((end.reason === "wrong" || end.reason === "early") && end.seconds
        && Number.isSafeInteger(end.seconds) && end.seconds > 0) {
        until.current = Date.now() + end.seconds * 1000;
        setSeconds(end.seconds);
      }
    } else {
      // Service calls can time out waiting for the list. The switch always
      // follows the watch, including a later change made in another window.
      await accounts.read().catch(() => undefined);
      if (call.signal.aborted) {
        return;
      }
    }
    request.current = undefined;
    setAnswer({ own, result: end });
    setIsPending(false);
  };

  useLayoutEffect(() => {
    active.current = onSubmit;
    return () => {
      active.current = undefined;
    };
  }, [onSubmit]);

  return { isOn, isConfirming, isPending, canChange, password, seconds, result, onChange, onCancel, onSubmit, onRefresh };
});
