// The language and direction text is shown in. The language is chosen when the app starts
// (catalog.ts) and `setLanguage` changes it; then every component renders again, so a component that
// reads this is current. Give `language` to a `useMemo` that makes text.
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
