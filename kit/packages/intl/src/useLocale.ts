// The language and direction text is shown in. The language is chosen when the app starts
// (catalog.ts), so this never changes while it runs; with a change of
// language (stage 5) a component that reads it renders again, as on any change of state.
import { currentChoice, type Language } from "./language.ts";

//
// Types.
//

export interface Locale {
  readonly language: Language;
  readonly direction: "ltr" | "rtl";
}

//
// Hook.
//

export function useLocale(): Locale {
  const { language, rules } = currentChoice();

  return { language, direction: rules.isRightToLeft ? "rtl" : "ltr" };
}
