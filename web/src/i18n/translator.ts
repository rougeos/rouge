import type { Locale } from './locales'
import { EN_MESSAGES } from './messages/en'
import { EN_PRODUCTS } from './messages/enProducts'

export type MessageKey = keyof typeof EN_MESSAGES | keyof typeof EN_PRODUCTS
export type Messages = Record<MessageKey, string>

export type MessageParams = Readonly<Record<string, string | number>>

export type TranslateFn = (key: MessageKey, params?: MessageParams) => string

const CATALOGS: Record<Locale, Messages> = {
  en: { ...EN_MESSAGES, ...EN_PRODUCTS },
}

export function translate(locale: Locale, key: MessageKey, params?: MessageParams): string {
  const catalog = CATALOGS[locale]
  const template = catalog[key] ?? CATALOGS.en[key]

  if (params === undefined) {
    return template
  }

  return template.replace(/\{([a-zA-Z0-9_]+)\}/g, (match, name: string) => {
    const value = params[name]
    if (value === undefined) {
      return match
    }
    return String(value)
  })
}

export function createTranslator(locale: Locale): TranslateFn {
  return (key, params) => translate(locale, key, params)
}
