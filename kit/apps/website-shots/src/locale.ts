// Locale selection for marketing screenshot fixtures.
// Defaults to English; prepared for `kit-canvas snapshot --locale` (T1655).

export const DEFAULT_SHOT_LOCALE = "en";

export function resolveShotLocale<L extends string>(supported: readonly L[], requested?: string): L {
  const candidate = requested ?? process.env.KIT_CANVAS_LOCALE ?? DEFAULT_SHOT_LOCALE;
  if ((supported as readonly string[]).includes(candidate)) {
    return candidate as L;
  }
  return supported[0];
}
