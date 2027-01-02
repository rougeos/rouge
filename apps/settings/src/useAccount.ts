import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { current, useSystemValue, watch, type Accounts } from "@rouge-kit/system";

export interface AccountController {
  readonly isAdministrator: boolean | undefined;
  readonly hasDevMode: boolean;
  /** Of the person's name, for the disc beside their account; undefined while it is not known. */
  readonly initials: string | undefined;
  readonly isChecking: boolean;
  readonly onRetry: () => void;
}

// Standalone Settings can run on a host without an accounts service.
// A missing service in the desktop session can mean it is still starting.
export function canStartSettings(accounts: Accounts, desktop: string | undefined) {
  const list = current(accounts.list);
  return list.kind === "value" ? list.value.own.isSignedIn === true
    : list.kind === "noService" && !desktop?.split(":").includes("Rouge");
}

// Pass the watch to the window so the first render sees this same reading.
export async function waitForAccount(accounts: Accounts, desktop: string | undefined, timeoutMs = 3000) {
  let stop: () => void = () => {};
  const ready = await new Promise<boolean>(resolve => {
    const timer = setTimeout(() => resolve(false), timeoutMs);
    const check = () => {
      if (canStartSettings(accounts, desktop)) {
        clearTimeout(timer);
        resolve(true);
      }
    };
    stop = watch(accounts.list, check);
    check();
  });
  if (!ready) {
    stop();
    return undefined;
  }
  return stop;
}

const firstOf = (word: string) => [...new Intl.Segmenter().segment(word)][0]!.segment;

// The first and the last word's first letters, as a person's initials are written.
export function initialsOf(name: string | undefined): string | undefined {
  const words = (name ?? "").trim().split(/\s+/).filter(Boolean);
  const ends = words.length > 1 ? [words[0]!, words.at(-1)!] : words;
  return ends.map(firstOf).join("").toLocaleUpperCase() || undefined;
}

export const useAccount = controller(function useAccount(
  accounts: Accounts, releaseStartupWatch: (() => void) | undefined,
): AccountController {
  const list = useSystemValue(accounts.list);
  const own = list.kind === "value" ? list.value.own : undefined;
  const [isChecking, setChecking] = useState(false);
  useEffect(() => {
    releaseStartupWatch?.();
  }, [releaseStartupWatch]);

  const onRetry = async () => {
    if (isChecking || current(accounts.list) !== list) {
      return;
    }
    setChecking(true);
    // The watch supplies the new value. A failed check leaves Check Again available.
    await accounts.read().catch(() => undefined);
    setChecking(false);
  };
  return {
    isAdministrator: own?.isSignedIn === true ? own.isAdministrator : undefined,
    hasDevMode: own?.isSignedIn === true && own.isAdministrator && own.hasDevMode === true,
    isChecking, onRetry,
    initials: own?.isSignedIn === true ? initialsOf(own.displayName ?? own.signInName) : undefined,
  };
});
