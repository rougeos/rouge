import type { FC, ReactNode } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import type { StandaloneProduct } from '../../products'
import { ProductHeader } from './productHeader'
import { ProductFooter } from './productFooter'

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
  min-h-screen
  bg-surface-1
  text-primary
`

const SkipLink = tiwi.a`
  sr-only
  focus:not-sr-only
  focus:fixed
  focus:start-4
  focus:top-4
  focus:z-50
  focus:rounded-lg
  focus:[background:var(--cx-ink)]
  focus:[color:var(--cx-canvas)]
  focus:px-4
  focus:py-2
`

//
// Component.
//

export const ProductShell: FC<ProductShellProps> = props => {
  const { product, children } = props
  const t = useTranslations()

  return (
    <Shell data-product={product.id} data-page={product.id}>
      <SkipLink href="#main-content">{t('shell.skipToContent')}</SkipLink>
      <ProductHeader product={product} />
      <main id="main-content">{children}</main>
      <ProductFooter product={product} />
    </Shell>
  )
}
