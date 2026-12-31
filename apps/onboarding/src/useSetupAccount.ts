import { useLayoutEffect, useRef, useState } from "react";
import { controller, mayConfirm } from "@rouge-kit/react";
import { checkComputerName, current, useSystemValue, write, type computer } from "@rouge-kit/system";
import type { FirstAccount, FirstAccountAnswers } from "@rouge-kit/system/first-account";
import { computerPage } from "./computerAnswers.ts";

//
// Types.
//

interface SetupAccountController {
  readonly offered: string | undefined;
  readonly isSaving: boolean;
  readonly hasFailed: boolean;
  readonly create: (name: string, zone: string, answers: FirstAccountAnswers, password: () => string) => void;
}

//
// Controller.
//

export const useSetupAccount = controller(function useSetupAccount(
  settings: typeof computer | undefined,
  account: Extract<FirstAccount, { kind: "ready" | "making" }>,
): SetupAccountController {
  const reading = useSystemValue(settings?.name);
  const offered = reading.kind === "value" ? reading.value.inForce || reading.value.defaultName : undefined;
  const [isSaving, setSaving] = useState(false);
  const [hasFailed, setFailed] = useState(false);
  const pending = useRef<symbol>(undefined);
  const active = useRef<SetupAccountController["create"]>(undefined);

  useLayoutEffect(() => {
    setSaving(false);
    return () => { pending.current = undefined; };
  }, [settings, account]);

  const create: SetupAccountController["create"] = async (name, zone, answers, password) => {
    if (!mayConfirm() || active.current !== create || pending.current || !settings
      || account.kind !== "ready" || !checkComputerName(name).isUsable) {
      return;
    }
    const request = Symbol();
    pending.current = request;
    setSaving(true);
    setFailed(false);
    const matches = () => {
      const language = current(settings.language);
      const keyboard = current(settings.keyboard);
      const timeZone = current(settings.timeZone);
      return language.kind === "value" && keyboard.kind === "value" && timeZone.kind === "value"
        && computerPage({ language: language.value, keyboard: keyboard.value, timeZone: timeZone.value },
          { language: answers.language, keyboard: { layout: answers.layout, variant: answers.variant } },
          "account", zone) === "account";
    };
    try {
      // Confirm the offered name too. The other settings can change during this write.
      const saved = matches() && await write(settings.name, name);
      const now = current(settings.name);
      if (!saved || saved.kind !== "done" || now.kind !== "value" || now.value.inForce !== name
        || now.value.kept.kind !== "answered" || now.value.kept.value !== name || !matches()) {
        if (pending.current === request) {
          setFailed(true);
        }
        return;
      }
      if (pending.current === request) {
        const value = password();
        if (value) {
          account.create(answers, value);
        }
      }
    } catch {
      if (pending.current === request) {
        setFailed(true);
      }
    } finally {
      if (pending.current === request) {
        pending.current = undefined;
        setSaving(false);
      }
    }
  };
  useLayoutEffect(() => {
    active.current = create;
    return () => { active.current = undefined; };
  });
  return { offered, isSaving, hasFailed, create };
});
