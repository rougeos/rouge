import type { FC, ReactNode } from 'react'
import { useRouterState } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import type { StandaloneProduct } from '../products'
import { ProductFooter } from './productFooter'
import { ProductHeader } from './productHeader'

//
// Props.
//

interface ProductShellProps {
  readonly product: StandaloneProduct
  readonly children: ReactNode
}

//
// Style.
//

const Shell = tiwi.div`
  flex
  min-h-screen
  flex-col
  bg-surface-1
  text-primary
`

const SkipLink = tiwi.a`
  sr-only
  focus:not-sr-only
  focus:fixed
  focus:start-4
  focus:top-4
  focus:z-overlay
  focus:rounded-lg
  focus:bg-accent
  focus:px-3
  focus:py-2
  focus:text-xs
  focus:font-medium
  focus:text-on-accent
  focus:outline-none
  focus:ring-2
  focus:ring-focus-ring
`

const Main = tiwi.main`
  flex-1
`

//
// Component.
//

export const ProductShell: FC<ProductShellProps> = props => {
  const { product, children } = props
  const t = useTranslations()
  const activePath = useRouterState({
    select: state => state.location.pathname,
  })

  return (
    <Shell data-product={product.id}>
      <SkipLink href="#main-content">{t('shell.skipToContent')}</SkipLink>
      <ProductHeader product={product} activePath={activePath} />
      <Main id="main-content">{children}</Main>
      <ProductFooter product={product} />
    </Shell>
  )
}
