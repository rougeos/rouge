// Centralized standalone product sub-site registry (specs/39-website.md §6, D544).
//
// Each entry drives ProductShell, ProductHeader, ProductFooter, and ProductDownloadCard
// while scoped accent colors live in web/src/styles/app.css under `[data-product="<id>"]`.
//
// To add another standalone product (such as the Apple ecosystem support sub-site once
// naming and copy are finalized):
// 1. Add its slug to `ProductId`.
// 2. Add a `StandaloneProduct` entry to `STANDALONE_PRODUCTS`.
// 3. Add a `[data-product="<id>"]` accent override block in `web/src/styles/app.css`.
// 4. Add its route file under `web/src/routes/<slug>.tsx`.
import { stripLocalePrefix } from './i18n'
import type { MessageKey } from './i18n'

export type ProductId = 'cosmos'

export type ProductPlatformId = 'macos' | 'windows' | 'linux' | 'os'

export interface ProductNavLink {
  readonly labelKey: MessageKey
  readonly href: string
  readonly isExternal?: boolean
}

export interface ProductPlatform {
  readonly id: ProductPlatformId
  readonly labelKey: MessageKey
  readonly badgeKey: MessageKey
  readonly summaryKey: MessageKey
  readonly requirementsKey: MessageKey
  readonly noteKey: MessageKey
  readonly isIncludedWithOs?: boolean
}

export interface StandaloneProduct {
  readonly id: ProductId
  readonly nameKey: MessageKey
  readonly route: string
  readonly subdomains: readonly string[]
  readonly nav: readonly ProductNavLink[]
  readonly platforms: readonly ProductPlatform[]
  readonly rfdId: string
  readonly rfdLabelKey: MessageKey
  readonly standaloneRfdId: string
  readonly standaloneRfdLabelKey: MessageKey
  readonly footerSummaryKey: MessageKey
  readonly statusNoteKey: MessageKey
}

export const COSMOS_PRODUCT: StandaloneProduct = {
  id: 'cosmos',
  nameKey: 'product.cosmos.name',
  route: '/cosmos',
  subdomains: ['cosmos'],
  nav: [
    { labelKey: 'product.cosmos.nav.overview', href: '/cosmos' },
    { labelKey: 'product.cosmos.nav.layouts', href: '#layouts' },
    { labelKey: 'product.cosmos.nav.features', href: '#features' },
    { labelKey: 'product.cosmos.nav.download', href: '#download' },
  ],
  platforms: [
    {
      id: 'macos',
      labelKey: 'product.cosmos.platform.macos.label',
      badgeKey: 'product.cosmos.platform.macos.badge',
      summaryKey: 'product.cosmos.platform.macos.summary',
      requirementsKey: 'product.cosmos.platform.macos.requirements',
      noteKey: 'product.cosmos.platform.macos.note',
    },
    {
      id: 'windows',
      labelKey: 'product.cosmos.platform.windows.label',
      badgeKey: 'product.cosmos.platform.windows.badge',
      summaryKey: 'product.cosmos.platform.windows.summary',
      requirementsKey: 'product.cosmos.platform.windows.requirements',
      noteKey: 'product.cosmos.platform.windows.note',
    },
    {
      id: 'linux',
      labelKey: 'product.cosmos.platform.linux.label',
      badgeKey: 'product.cosmos.platform.linux.badge',
      summaryKey: 'product.cosmos.platform.linux.summary',
      requirementsKey: 'product.cosmos.platform.linux.requirements',
      noteKey: 'product.cosmos.platform.linux.note',
    },
    {
      id: 'os',
      labelKey: 'product.cosmos.platform.os.label',
      badgeKey: 'product.cosmos.platform.os.badge',
      summaryKey: 'product.cosmos.platform.os.summary',
      requirementsKey: 'product.cosmos.platform.os.requirements',
      noteKey: 'product.cosmos.platform.os.note',
      isIncludedWithOs: true,
    },
  ],
  rfdId: 'D69',
  rfdLabelKey: 'product.cosmos.footer.rfdLink',
  standaloneRfdId: 'D544',
  standaloneRfdLabelKey: 'product.cosmos.footer.standaloneRfdLink',
  footerSummaryKey: 'product.cosmos.footer.summary',
  statusNoteKey: 'product.cosmos.footer.statusNote',
}

export const STANDALONE_PRODUCTS: readonly StandaloneProduct[] = [COSMOS_PRODUCT]

export const PRODUCTS_BY_ID: Record<ProductId, StandaloneProduct> = {
  cosmos: COSMOS_PRODUCT,
}

export function getProductById(id: ProductId): StandaloneProduct {
  return PRODUCTS_BY_ID[id]
}

export function resolveProductFromPath(pathname: string): StandaloneProduct | undefined {
  const cleanPath = stripLocalePrefix(pathname)
  return STANDALONE_PRODUCTS.find(
    product => cleanPath === product.route || cleanPath.startsWith(`${product.route}/`),
  )
}

export function resolveProductFromHostname(hostname: string): StandaloneProduct | undefined {
  const normalized = hostname.trim().toLowerCase()
  const label = normalized.split('.')[0]
  if (label === undefined || label.length === 0) {
    return undefined
  }
  return STANDALONE_PRODUCTS.find(product => product.subdomains.includes(label))
}
