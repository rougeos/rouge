import type { FC, ReactNode } from 'react'
import {
  HeadContent,
  Link,
  Outlet,
  Scripts,
  createRootRoute,
  useRouterState,
} from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { Eyebrow } from '../components/eyebrow'
import { ProductShell } from '../components/productShell'
import { SectionContainer } from '../components/sectionContainer'
import { SiteShell } from '../components/siteShell'
import {
  DEFAULT_LOCALE,
  LOCALE_INFO,
  LocaleProvider,
  resolveLocaleFromPath,
  translate,
  useLocale,
} from '../i18n'
import type { Locale } from '../i18n'
import { APPEARANCE_INIT_SCRIPT } from '../lib/appearance'
import { resolveProductFromPath } from '../products'
import appCss from '../styles/app.css?url'

//
// Props.
//

interface RootDocumentProps {
  readonly locale: Locale
  readonly children: ReactNode
}

//
// Style.
//

const Body = tiwi.body`
  min-h-screen
  bg-surface-1
  text-primary
  antialiased
`

const NotFoundStack = tiwi.div`
  space-y-5
`

const NotFoundTitle = tiwi.h1`
  text-3xl
  font-semibold
  text-primary
  sm:text-4xl
`

const NotFoundDescription = tiwi.p`
  max-w-lg
  text-base
  leading-relaxed
  text-secondary
`

const BackLink = tiwi(Link)`
  inline-flex
  min-h-11
  items-center
  rounded-lg
  bg-inverse
  px-4
  py-2.5
  text-sm
  font-medium
  text-on-inverse
  transition-opacity
  hover:opacity-85
  sm:min-h-0

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

//
// Component.
//

const RootDocument: FC<RootDocumentProps> = props => {
  const { locale, children } = props
  const { dir } = LOCALE_INFO[locale]

  return (
    <html lang={locale} dir={dir} suppressHydrationWarning>
      <head>
        <HeadContent />
      </head>
      <Body>
        {children}
        <Scripts />
      </Body>
    </html>
  )
}

const NotFoundView: FC = () => {
  const { t, localize } = useLocale()

  return (
    <SectionContainer width="narrow" spacing="hero">
      <NotFoundStack>
        <Eyebrow>{t('notFound.eyebrow')}</Eyebrow>
        <NotFoundTitle>{t('notFound.title')}</NotFoundTitle>
        <NotFoundDescription>
          {t('notFound.description', { brand: BRAND.name })}
        </NotFoundDescription>
        <div>
          <BackLink to={localize('/')}>{t('notFound.backHome')}</BackLink>
        </div>
      </NotFoundStack>
    </SectionContainer>
  )
}

const RootComponent: FC = () => {
  const pathname = useRouterState({
    select: state => state.location.pathname,
  })
  const locale = resolveLocaleFromPath(pathname)
  const activeProduct = resolveProductFromPath(pathname)

  return (
    <RootDocument locale={locale}>
      <LocaleProvider locale={locale}>
        {activeProduct !== undefined ? (
          <ProductShell product={activeProduct}>
            <Outlet />
          </ProductShell>
        ) : (
          <SiteShell>
            <Outlet />
          </SiteShell>
        )}
      </LocaleProvider>
    </RootDocument>
  )
}

export const Route = createRootRoute({
  head: () => {
    const description = translate(DEFAULT_LOCALE, 'brand.description')

    return {
      meta: [
        { charSet: 'utf-8' },
        { name: 'viewport', content: 'width=device-width, initial-scale=1' },
        { title: BRAND.pageTitle() },
        { name: 'description', content: description },
        { property: 'og:title', content: BRAND.pageTitle() },
        { property: 'og:description', content: description },
        { property: 'og:type', content: 'website' },
      ],
      links: [{ rel: 'stylesheet', href: appCss }],
      scripts: [{ children: APPEARANCE_INIT_SCRIPT }],
    }
  },
  component: RootComponent,
  notFoundComponent: NotFoundView,
})
