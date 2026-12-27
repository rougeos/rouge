import { BRAND, type AudienceId } from '../../brand'
import { DEFAULT_LOCALE, translate } from '../../i18n'
import audienceCss from '../../styles/audience.css?url'
import inter from '@fontsource-variable/inter/files/inter-latin-wght-normal.woff2?url'
import fira from '@fontsource-variable/fira-code/files/fira-code-latin-wght-normal.woff2?url'
import display from '@fontsource-variable/inter/files/inter-latin-standard-normal.woff2?url'

export function audienceHead(audience: AudienceId) {
  const title = translate(DEFAULT_LOCALE, `${audience}.title`, { brand: BRAND.name })
  const description = translate(DEFAULT_LOCALE, `${audience}.description`, { brand: BRAND.name })
  return {
    meta: [
      { title },
      { name: 'description', content: description },
      { property: 'og:title', content: title },
      { property: 'og:description', content: description },
    ],
    links: [
      { rel: 'stylesheet', href: audienceCss },
      ...(audience === 'developers' ? [inter, display, fira] : [inter, display]).map(href => ({
        rel: 'preload', href, as: 'font', type: 'font/woff2', crossOrigin: 'anonymous' as const,
      })),
    ],
  }
}
