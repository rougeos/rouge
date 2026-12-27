// Centralized brand configuration.
// Keep product name, navigation structure, links, and domain references here so renaming
// under Q79 is a single-file change. User-facing copy lives in web/src/i18n/messages/.
import { DEFAULT_LOCALE, translate } from './i18n'
import type { Locale, MessageKey } from './i18n'

export interface BrandLink {
  readonly labelKey: MessageKey
  readonly href: string
  readonly isExternal?: boolean
}

export interface BrandFooterColumn {
  readonly headingKey: MessageKey
  readonly links: readonly BrandLink[]
}

export interface BrandConfig {
  readonly name: string
  readonly repoUrl: string
  readonly domain: string
  readonly helpPath: string
  readonly workerName: string
  readonly license: string
  readonly nav: readonly BrandLink[]
  readonly footerColumns: readonly BrandFooterColumn[]
  readonly pageTitle: (sectionKey?: MessageKey, locale?: Locale) => string
}

const REPO_URL = 'https://github.com/rougeos/rouge'
const HELP_PATH = '/help'

export const AUDIENCES = {
  developers: { labelKey: 'audience.developers', href: '/for/developers' },
  apple: { labelKey: 'audience.apple', href: '/for/apple-fans' },
  windows: { labelKey: 'audience.windows', href: '/for/windows-switchers' },
} as const satisfies Record<string, BrandLink>

export const BRAND: BrandConfig = {
  name: 'Rouge',
  repoUrl: REPO_URL,
  domain: 'rouge.example',
  helpPath: HELP_PATH,
  workerName: 'rouge-web',
  license: 'MIT',
  nav: [
    { labelKey: 'nav.overview', href: '/' },
    { labelKey: 'nav.guide', href: '/guide' },
    { labelKey: 'nav.rfds', href: '/rfds' },
    { labelKey: 'nav.github', href: REPO_URL, isExternal: true },
  ],
  footerColumns: [
    {
      headingKey: 'footer.heading.product',
      links: [
        { labelKey: 'nav.overview', href: '/' },
        { labelKey: 'nav.guide', href: '/guide' },
        { labelKey: 'nav.help', href: HELP_PATH },
      ],
    },
    {
      headingKey: 'footer.heading.for',
      links: Object.values(AUDIENCES),
    },
    {
      headingKey: 'footer.heading.architecture',
      links: [
        { labelKey: 'nav.rfds', href: '/rfds' },
        { labelKey: 'footer.link.vision', href: `${REPO_URL}/blob/main/specs/00-vision.md`, isExternal: true },
      ],
    },
    {
      headingKey: 'footer.heading.project',
      links: [
        { labelKey: 'nav.github', href: REPO_URL, isExternal: true },
        { labelKey: 'footer.link.health', href: '/api/health' },
      ],
    },
  ],
  pageTitle(sectionKey?: MessageKey, locale: Locale = DEFAULT_LOCALE): string {
    if (sectionKey === undefined) {
      return BRAND.name
    }
    return translate(locale, 'meta.pageTitle', {
      section: translate(locale, sectionKey),
      brand: BRAND.name,
    })
  },
}
