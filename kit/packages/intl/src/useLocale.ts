// The language and direction text is shown in. A first form (stage 1): the language is chosen
// when the app starts (`KIT_LANG`), so this never changes while it runs; with a change of
// language (stage 5) a component that reads it renders again, as on any change of state.
import { currentLanguage, type Language } from "./language.ts";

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
  return { language: currentLanguage(), direction: "ltr" };
}
