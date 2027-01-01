// The installed computer's confirmed answers (T497, D421). The installer's values
// are suggestions. Only a reading of the computer can tell us what survived.
import type { ComputerKeyboard, KeyboardLayout, Remembered, WriteResult } from "@rouge-kit/system";

export interface ComputerAnswers {
  readonly language: string;
  readonly keyboard: ComputerKeyboard;
}

export interface ZoneChoice {
  readonly zone: string;
  readonly city: string;
  readonly number?: number;
}

export function zoneChoice(zone: string): ZoneChoice {
  return { zone, city: (zone.split("/").at(-1) ?? zone).replaceAll("_", " ") };
}

export interface InstallerSuggestions {
  readonly language?: string;
  readonly keyboard?: ComputerKeyboard;
  readonly timeZone?: string;
  readonly isLarge?: boolean;
  readonly isStrong?: boolean;
  readonly isStill?: boolean;
}

export interface ComputerReading {
  readonly timeZone?: Remembered<string>;
  readonly language: Remembered<string> | undefined;
  readonly keyboard: Remembered<ComputerKeyboard> | undefined;
}

export interface ComputerSettings {
  readonly read: () => ComputerReading;
  readonly setLanguage: (value: string) => Promise<WriteResult>;
  readonly setKeyboard: (value: ComputerKeyboard) => Promise<WriteResult>;
}

// Match the installer's eight languages (D262). The keyboard suggestion follows
// the language only until the person picks a layout.
export const LANGUAGES = [
  { value: "en_US.UTF-8", layout: "us" },
  { value: "de_DE.UTF-8", layout: "de" },
  { value: "es_ES.UTF-8", layout: "es" },
  { value: "fr_FR.UTF-8", layout: "fr" },
  { value: "it_IT.UTF-8", layout: "it" },
  { value: "ko_KR.UTF-8", layout: "kr" },
  { value: "pt_BR.UTF-8", layout: "br" },
  { value: "zh_CN.UTF-8", layout: "cn" },
];

export function installerSuggestions(text: string | undefined): InstallerSuggestions {
  if (!text) {
    return {};
  }
  try {
    const data = JSON.parse(text);
    if (data?.version !== 1) {
      return {};
    }
    const { language, keyboard, timeZone, accessibility } = data;
    return {
      // The setup service has checked this against the installed locales. A region
      // outside the eight default rows is still a valid preselection.
      language: typeof language === "string" && /^[A-Za-z0-9_]{1,32}(\.[A-Za-z0-9-]{1,16})?(@[A-Za-z0-9]{1,16})?$/.test(language)
        ? language : undefined,
      keyboard: typeof keyboard?.layout === "string" && typeof keyboard?.variant === "string"
        ? { layout: keyboard.layout, variant: keyboard.variant } : undefined,
      // The picker still requires an exact match in the current system list.
      timeZone: typeof timeZone === "string" && timeZone !== "UTC" && timeZone.length <= 128
        && /^[A-Za-z0-9_+.-]+(?:\/[A-Za-z0-9_+.-]+)*$/.test(timeZone) ? timeZone : undefined,
      isLarge: accessibility?.largerText === true,
      isStrong: accessibility?.moreContrast === true,
      isStill: accessibility?.lessMotion === true,
    };
  } catch {
    return {};
  }
}

export function sameKeyboard(a: ComputerKeyboard | undefined, b: ComputerKeyboard): boolean {
  return a?.layout === b.layout && a.variant === b.variant;
}

function isKnown<T>(reading: Remembered<T> | undefined): reading is Remembered<T> {
  return reading?.kept.kind === "unanswered" || (reading?.kept.kind === "answered" && reading.kept.value !== undefined);
}

function hasLanguage(language: Remembered<string> | undefined, wanted: string) {
  return language?.kept.kind === "answered" && language.kept.value === wanted && language.inForce === wanted;
}

export function hasAnswers(reading: ComputerReading, wanted: ComputerAnswers): boolean {
  const { language, keyboard } = reading;
  return hasLanguage(language, wanted.language)
    && keyboard?.kept.kind === "answered" && sameKeyboard(keyboard.kept.value, wanted.keyboard)
    && sameKeyboard(keyboard.inForce, wanted.keyboard);
}

// A list such as us,ch with variants ,fr is one answer. Never silently drop its tail.
export function listedKeyboard(layouts: readonly KeyboardLayout[], value: ComputerKeyboard): boolean {
  const names = value.layout.split(",");
  const variants = value.variant.split(",");
  return variants.length <= names.length && names.every((name, i) =>
    layouts.some(one => one.layout === name && one.variant === (variants[i] ?? "")));
}

// Welcome and any error can speak the person's language while the keyboard is still loading.
export function computerLanguage(
  reading: ComputerReading, suggestions: InstallerSuggestions, edits: Partial<ComputerAnswers>,
): string | undefined {
  const { language } = reading;
  if (!isKnown(language)) {
    return undefined;
  }
  const saved = language.kept.kind === "answered" ? language.kept.value : undefined;
  return edits.language ?? saved ?? suggestions.language ?? language.inForce ?? LANGUAGES[0].value;
}

export function languageDraft(
  reading: ComputerReading,
  layouts: readonly KeyboardLayout[],
  suggestions: InstallerSuggestions,
  edits: Partial<ComputerAnswers>,
): ComputerAnswers | undefined {
  const { keyboard } = reading;
  const locale = computerLanguage(reading, suggestions, edits);
  if (!locale || !isKnown(keyboard)) {
    return undefined;
  }
  const preferred = edits.keyboard ?? (keyboard.kept.kind === "answered" ? keyboard.kept.value : undefined);
  const suggested = suggestions.keyboard;
  const layout = LANGUAGES.find(item => item.value === locale)?.layout ?? locale.split("_")[1]?.split(".")[0].toLowerCase();
  const choice = preferred
    ?? (suggested && listedKeyboard(layouts, suggested) ? suggested : undefined)
    ?? layouts.find(one => one.layout === layout && one.variant === "")
    ?? (keyboard.inForce && listedKeyboard(layouts, keyboard.inForce) ? keyboard.inForce : undefined)
    ?? layouts.find(one => one.layout === "us" && one.variant === "");
  return choice && { language: locale, keyboard: { layout: choice.layout, variant: choice.variant } };
}

export type ComputerPage = "welcome" | "language" | "network" | "zone" | "privacy" | "account";

// Keep drafts across a live language change. A fresh process has no draft, so
// the only thing it can resume from is the computer's confirmed answers.
export interface ComputerDraft {
  readonly edits: Partial<ComputerAnswers>;
  readonly page?: ComputerPage;
  readonly zone?: ZoneChoice;
}

export function computerDraft() {
  let value: ComputerDraft = { edits: {} };
  const observers = new Set<() => void>();
  return {
    read: () => value,
    keep: (next: ComputerDraft) => {
      value = next;
      observers.forEach(tell => tell());
    },
    subscribe: (tell: () => void) => {
      observers.add(tell);
      return () => observers.delete(tell);
    },
  };
}

export function computerPage(reading: ComputerReading, value: ComputerAnswers | undefined, page?: ComputerPage, chosenZone?: string): ComputerPage {
  if (page === "welcome" || page === "language") {
    return page;
  }
  if (value && hasAnswers(reading, value)) {
    const zone = reading.timeZone;
    const confirmed = zone?.kept.kind === "answered" && zone.kept.value && zone.kept.value !== "UTC"
      && zone.kept.value === zone.inForce && (!chosenZone || chosenZone === zone.kept.value);
    // A new reading must never advance a pending or refused write.
    if (page === "zone" || page === "network") {
      return page;
    }
    if (confirmed) {
      return page === "account" ? page : "privacy";
    }
    return page === "privacy" || page === "account" ? "zone" : "network";
  }
  if (!page && reading.language?.kept.kind === "unanswered" && reading.keyboard?.kept.kind === "unanswered") {
    return "welcome";
  }
  return "language";
}

export type SaveFailure = "unknown" | "notKept" | "refused" | "unavailable";

// A late reply on one setting can arrive while the other is being saved.
// Recheck the whole pair after the last write. Nothing retries by itself.
export async function saveComputerAnswers(settings: ComputerSettings, wanted: ComputerAnswers): Promise<SaveFailure | undefined> {
  const failure = (result: WriteResult): SaveFailure | undefined => {
    switch (result.kind) {
      case "done": return undefined;
      case "unknown": return "unknown";
      case "notKept": return "notKept";
      case "refused": return "refused";
      default: return "unavailable";
    }
  };
  const start = settings.read();
  if (!isKnown(start.language) || !isKnown(start.keyboard)) {
    return "unavailable";
  }
  if (!hasLanguage(start.language, wanted.language)) {
    const reason = failure(await settings.setLanguage(wanted.language));
    if (reason) {
      return reason;
    }
  }
  const now = settings.read();
  if (!hasLanguage(now.language, wanted.language) || !isKnown(now.keyboard)) {
    return "unknown";
  }
  if (!hasAnswers(now, wanted)) {
    const reason = failure(await settings.setKeyboard(wanted.keyboard));
    if (reason) {
      return reason;
    }
  }
  return hasAnswers(settings.read(), wanted) ? undefined : "unknown";
}
