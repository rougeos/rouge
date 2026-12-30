import type {Locale} from "./locales";
import {EN_MESSAGES} from "./messages/en";
import type {MessageKey, Messages} from "./messages/en";

export type MessageParams = Readonly<Record<string, string | number>>;

export type TranslateFn = (key: MessageKey, params?: MessageParams) => string;

const CATALOGS: Record<Locale, Messages> = {
  en: EN_MESSAGES,
};

export function translate(
  locale: Locale,
  key: MessageKey,
  params?: MessageParams
): string {
  const catalog = CATALOGS[locale];
  return formatMessage(catalog[key] ?? EN_MESSAGES[key], params);
}

export function formatMessage(
  template: string,
  params?: MessageParams
): string {
  if (params === undefined) {
    return template;
  }

  return template.replace(/\{([a-zA-Z0-9_]+)\}/g, (match, name: string) => {
    const value = params[name];
    if (value === undefined) {
      return match;
    }
    return String(value);
  });
}

export function createTranslator(locale: Locale): TranslateFn {
  return (key, params) => translate(locale, key, params);
}
