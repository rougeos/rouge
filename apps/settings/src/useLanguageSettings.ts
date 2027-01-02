// One's own language, further languages and formats, and their changes (T2170, T2173). They count
// from the next sign-in: what the session was started with says what is in use until then. A
// choice that was not saved is kept for the person to look at again, for the same account alone,
// and nothing is sent again by itself.
import { useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import {
  computer, current, useSystemValue, type Accounts, type AccountsService, type OwnAccount,
} from "@rouge-kit/system";
import { localeKey } from "./locales.ts";

//
// Types.
//

/** What a press would save: `"computer"` is the computer's language, `"language"` formats that
 *  follow the language. */
export interface LanguageChoice {
  readonly language?: string;
  readonly moreLanguages?: readonly string[];
  readonly formats?: string;
}

/** What the session was started with (os/accounts/src/userdb.rs, `session`). */
export type Session = Readonly<Record<string, string | undefined>>;

export type Unsaved = "changed" | "notKnown" | "busy" | "failed";

export interface LanguageSettingsController {
  /** `signInAgain`: the account's languages are not known until its person signs in again. */
  readonly status: "unknown" | "noService" | "signInAgain" | "ready";
  readonly revision: number | undefined;
  /** The saved language; undefined is the computer's. */
  readonly language: string | undefined;
  readonly moreLanguages: readonly string[];
  /** The saved formats; undefined follows the language. */
  readonly formats: string | undefined;
  /** What the computer runs in, for a person with no language of their own; undefined while not known. */
  readonly computerLanguage: string | undefined;
  /** The saved choice is not the one this session runs in. */
  readonly isLanguageWaiting: boolean;
  readonly isMoreWaiting: boolean;
  readonly isFormatsWaiting: boolean;
  readonly canChange: boolean;
  readonly isPending: boolean;
  readonly unsaved: { readonly choice: LanguageChoice; readonly reason: Unsaved } | undefined;
  /** `revision` is the account's as the person saw it when they chose. */
  readonly onSave: (choice: LanguageChoice, revision: number) => void;
  readonly onDiscard: () => void;
}

//
// Constants.
//

// What the image runs in where nobody has chosen a language (the system's README, "inForce").
const IMAGE_LANGUAGE = "en_US.UTF-8";

//
// Functions.
//

const keysOf = (locales: readonly string[]) => [...new Set(locales.map(localeKey))].join(":");

const isSaved = (own: OwnAccount, { language, moreLanguages, formats }: LanguageChoice) =>
  (language === undefined || language === (own.language ?? "computer"))
  && (moreLanguages === undefined || moreLanguages.join(":") === own.moreLanguages.join(":"))
  && (formats === undefined || formats === (own.formats ?? "language"));

//
// Controller.
//

export const useLanguageSettings = controller(function useLanguageSettings(
  accounts: Accounts, service: Pick<AccountsService, "change">, session: Session,
): LanguageSettingsController {
  const list = useSystemValue(accounts.list);
  const computers = useSystemValue(computer.language);
  const own = list.kind === "value" && list.value.own.isSignedIn === true ? list.value.own : undefined;
  const [isPending, setIsPending] = useState(false);
  const [held, setHeld] = useState<{ id: string; choice: LanguageChoice; reason: Unsaved }>();
  const isSending = useRef(false);
  const isKnown = own !== undefined && own.displayName !== undefined;
  const computerLanguage = computers.kind === "value" ? computers.value.inForce ?? IMAGE_LANGUAGE : undefined;
  const effective = isKnown ? own.language ?? computerLanguage : undefined;
  const inUse = session.LANG;
  const inUseAll = (session.PANGO_LANGUAGE ?? session.LANGUAGE ?? inUse)?.split(":");
  const formats = isKnown ? own.formats ?? effective : undefined;
  const inUseFormats = session.LC_TIME ?? inUse;

  const onSave = async (choice: LanguageChoice, revision: number) => {
    const now = current(accounts.list);
    if (isSending.current || now.kind !== "value") {
      return;
    }
    const { id } = now.value.own;
    // A change made elsewhere since the person looked is not written over.
    if (now.value.own.revision !== revision) {
      setHeld({ id, choice, reason: "changed" });
      return;
    }
    isSending.current = true;
    setIsPending(true);
    let reason: Unsaved | undefined;
    try {
      const end = await service.change({ revision, ...choice } as Parameters<AccountsService["change"]>[0]);
      reason = end.kind === "done" ? undefined
        : end.kind === "notKnown" ? "notKnown"
        : end.reason === "changed" || end.reason === "busy" ? end.reason
        : "failed";
    } catch {
      reason = "notKnown";
    }
    await accounts.read().catch(() => undefined);
    isSending.current = false;
    setIsPending(false);
    setHeld(reason && { id, choice, reason });
  };

  return {
    status: list.kind === "noService" ? "noService" : own === undefined ? "unknown" : isKnown ? "ready" : "signInAgain",
    revision: own?.revision,
    language: isKnown ? own.language : undefined,
    moreLanguages: isKnown ? own.moreLanguages : [],
    formats: isKnown ? own.formats : undefined,
    computerLanguage,
    isLanguageWaiting: !!effective && !!inUse && localeKey(effective) !== localeKey(inUse),
    isMoreWaiting: !!effective && !!inUseAll && keysOf([effective, ...own!.moreLanguages]) !== keysOf(inUseAll),
    isFormatsWaiting: !!formats && !!inUseFormats && localeKey(formats) !== localeKey(inUseFormats),
    canChange: isKnown && own.may.includes("change") && !isPending,
    isPending,
    unsaved: isKnown && held?.id === own.id && !isSaved(own, held.choice) ? held : undefined,
    onSave,
    onDiscard: () => setHeld(undefined),
  };
});
