import { AUDIENCES, BRAND } from '../brand'
import { resolveLocaleFromPath, translate } from '../i18n'
import type { MessageKey } from '../i18n'

export function audienceHead(audience: keyof typeof AUDIENCES, lead: MessageKey, pathname: string) {
  const locale = resolveLocaleFromPath(pathname)
  const title = BRAND.pageTitle(AUDIENCES[audience].labelKey, locale)
  const description = translate(locale, lead, { brand: BRAND.name })

  return {
    meta: [
      { title },
      { name: 'description', content: description },
      { property: 'og:title', content: title },
      { property: 'og:description', content: description },
    ],
  }
}
