import type { LocationRewrite } from '@tanstack/react-router'
import { BRAND } from './brand'
import { stripLocalePrefix, type MessageKey } from './i18n'

// The id is also the data-product scope. Register a product only once it has
// a name, a matching file route and its own palette (spec 39, section 6).
export interface StandaloneProduct {
  readonly id: string
  readonly name: string
  readonly icon: string
  readonly path: `/${string}`
  readonly hostname: string
  readonly sections: readonly {
    readonly href: `#${string}`
    readonly label: MessageKey
  }[]
}

export const PRODUCTS = {
  cosmos: {
    id: 'cosmos',
    name: BRAND.cosmos,
    icon: '/cosmos/orbit.svg',
    path: '/cosmos',
    hostname: `cosmos.${BRAND.domain}`,
    sections: [
      { href: '#overview', label: 'nav.overview' },
      { href: '#layout', label: 'cosmos.layout' },
      { href: '#bookmarks', label: 'cosmos.bookmarks' },
      { href: '#agents', label: 'cosmos.agents' },
      { href: '#download', label: 'product.download' },
    ],
  },
} as const satisfies Record<string, StandaloneProduct>

export function resolveProductFromPath(pathname: string) {
  const path = stripLocalePrefix(pathname).replace(/\/$/, '')
  return Object.values(PRODUCTS).find(product => product.path === path)
}

export function resolveProductFromHostname(hostname: string) {
  const host = hostname.toLowerCase().replace(/\.$/, '')
  return Object.values(PRODUCTS).find(product => product.hostname === host)
}

// The Worker and hydrated router share this mapping. A family link from
// the product host must leave that host, or "/" would reopen the product.
export const productRewrite: LocationRewrite = {
  input: ({ url }) => {
    const product = resolveProductFromHostname(url.hostname)
    if (product && url.pathname === '/') {
      url.pathname = product.path
    }
    return url
  },
  output: ({ url }) => {
    const product = resolveProductFromHostname(url.hostname)
    if (!product) {
      return url
    }
    const publicUrl = new URL(url)
    if (url.pathname === product.path) {
      publicUrl.pathname = '/'
    } else {
      publicUrl.hostname = BRAND.domain
    }
    return publicUrl
  },
}
