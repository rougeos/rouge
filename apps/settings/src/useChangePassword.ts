import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { controller, mayConfirm, usePassword, type Password } from "@rouge-kit/react";
import {
  current, useSystemValue, type AccountChange, type Accounts, type AccountsService, type OwnAccount,
} from "@rouge-kit/system";

interface Invalid {
  readonly field: "password" | "newPassword" | "repeat";
  readonly reason: "empty" | "notSame" | "wrong" | "value";
}

export interface ChangePasswordController {
  readonly status: "ready" | "unknown" | "noService" | "notAllowed";
  readonly isKnownToAdministrator: boolean;
  readonly password: Password;
  readonly newPassword: Password;
  readonly repeat: Password;
  readonly isPending: boolean;
  readonly canChange: boolean;
  readonly seconds: number;
  readonly result: AccountChange | undefined;
  readonly invalid: Invalid | undefined;
  readonly onSubmit: () => void;
  readonly onCancel: () => void;
}

function canEdit(own: OwnAccount) {
  return own.isSignedIn !== false && own.may.includes("setPassword");
}

// Only the window keeps a request and the service's wait across visits. The
// three fields belong to one visit and one revision of the signed-in account.
export const useChangePassword = controller(function useChangePassword(
  accounts: Accounts, service: Pick<AccountsService, "setPassword">, isOpen = true,
): ChangePasswordController {
  const [isPending, setIsPending] = useState(false);
  const [seconds, setSeconds] = useState(0);
  const until = useRef(0);
  const list = useSystemValue(isOpen || isPending || seconds > 0 ? accounts.list : undefined);
  const own = list.kind === "value" && canEdit(list.value.own) ? list.value.own : undefined;
  const status = list.kind !== "value" ? list.kind : own ? "ready" : "notAllowed";
  const request = useRef<AbortController | undefined>(undefined);
  const active = useRef<(() => void) | undefined>(undefined);
  const visit = useRef(0);
  const [invalid, setInvalid] = useState<Invalid>();
  const [answer, setAnswer] = useState<{ revision: number; result: AccountChange }>();
  const result = answer && (answer.revision === own?.revision
    || (answer.result.kind === "done" && answer.result.revision === own?.revision)) ? answer.result : undefined;
  const canChange = isOpen && !!own && !isPending && seconds === 0;

  function clear() {
    password.clear();
    newPassword.clear();
    repeat.clear();
    setInvalid(undefined);
  }

  function reset() {
    clear();
    setAnswer(undefined);
  }

  const password = usePassword({ onExpire: reset });
  const newPassword = usePassword({ onExpire: reset });
  const repeat = usePassword({ repeats: newPassword, onExpire: reset });
  const isEmpty = password.isEmpty && newPassword.isEmpty && repeat.isEmpty;
  const hasFieldError = !!invalid && { password, newPassword, repeat }[invalid.field].isEmpty;

  // clear() is acknowledged by the field. Keep the reason until it has
  // been empty and the person starts correcting it, even after a refusal.
  useLayoutEffect(() => {
    if (!hasFieldError) {
      setInvalid(undefined);
      if (!isEmpty) {
        setAnswer(undefined);
      }
    }
  }, [hasFieldError, isEmpty]);

  useLayoutEffect(() => {
    setIsPending(false);
    setSeconds(0);
    return () => {
      request.current?.abort();
      request.current = undefined;
    };
  }, [accounts.list, service, own?.id]);

  useLayoutEffect(() => {
    visit.current++;
    reset();
  }, [accounts.list, service, own?.id, isOpen]);

  useLayoutEffect(() => {
    clear();
  }, [own?.revision]);

  useEffect(() => {
    if (seconds > 0) {
      const timer = setTimeout(() => {
        const left = Math.ceil((until.current - Date.now()) / 1000);
        setSeconds(Math.max(0, Math.min(seconds - 1, left)));
      }, 1000);
      return () => clearTimeout(timer);
    }
  }, [seconds]);

  const onSubmit = async () => {
    if (!mayConfirm() || !canChange || !own || active.current !== onSubmit || current(accounts.list) !== list) {
      return;
    }
    setAnswer(undefined);
    if (password.isEmpty) {
      return setInvalid({ field: "password", reason: "empty" });
    }
    if (newPassword.isEmpty) {
      return setInvalid({ field: "newPassword", reason: "empty" });
    }
    if (repeat.isEmpty || !repeat.isSame) {
      setInvalid({ field: "repeat", reason: repeat.isEmpty ? "empty" : "notSame" });
      repeat.clear();
      return;
    }

    // Guard a second press in this turn. Send immediately. Kit checks the
    // repetition itself and only the first two handles belong in this call.
    active.current = undefined;
    const call = new AbortController();
    request.current = call;
    const page = visit.current;
    setInvalid(undefined);
    setIsPending(true);
    let end: AccountChange;
    try {
      end = await service.setPassword({ revision: own.revision, password, newPassword }, { signal: call.signal });
    } catch {
      end = { kind: "notKnown" };
    }
    if (call.signal.aborted) {
      return;
    }
    request.current = undefined;
    setIsPending(false);
    const latest = current(accounts.list);
    if (latest.kind !== "value" || latest.value.own.id !== own.id || !canEdit(latest.value.own)) {
      return;
    }
    if (end.kind === "refused" && (end.reason === "wrong" || end.reason === "early")
      && end.seconds && Number.isSafeInteger(end.seconds) && end.seconds > 0) {
      until.current = Date.now() + end.seconds * 1000;
      setSeconds(end.seconds);
    }
    if (page !== visit.current) {
      return;
    }
    // The service writes the new revision before it answers. A refusal
    // about the old fields must not follow a more recent account change.
    const revision = latest.value.own.revision;
    if (revision !== own.revision && end.kind === "refused" && end.reason !== "changed") {
      return;
    }
    setAnswer({ revision, result: end });
    if (end.kind !== "refused" || end.reason === "changed" || end.reason === "notAllowed" || end.reason === "notYet") {
      clear();
    } else if (end.reason === "wrong" || (end.reason === "value" && end.field === "password")) {
      password.clear();
      setInvalid({ field: "password", reason: end.reason });
    } else if (end.reason === "value" && end.field === "newPassword") {
      newPassword.clear();
      repeat.clear();
      setInvalid({ field: "newPassword", reason: "value" });
    } else if (end.reason === "notSame") {
      repeat.clear();
      setInvalid({ field: "repeat", reason: "notSame" });
    }
  };

  useLayoutEffect(() => {
    active.current = canChange ? onSubmit : undefined;
    return () => {
      active.current = undefined;
    };
  }, [canChange, onSubmit]);

  return {
    status, isKnownToAdministrator: own?.isPasswordKnownToAdministrator === true,
    password, newPassword, repeat, isPending, canChange, seconds, result, invalid,
    onSubmit, onCancel: () => {
      if (!request.current) {
        reset();
      }
    },
  };
});
