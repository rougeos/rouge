import type { FC } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useLocale } from '../../i18n'
import type { StandaloneProduct } from '../../products'

//
// Props.
//

interface ProductFooterProps {
  readonly product: StandaloneProduct
}

//
// Style.
//

const Footer = tiwi.footer`
  product-width
  flex
  flex-wrap
  items-center
  gap-x-5
  gap-y-3
  py-8
  text-xs
  text-secondary
  [&_a:hover]:underline
`

const Home = tiwi(Link)`
  font-semibold
  text-primary
`

const Product = tiwi.a`
  me-auto
`

//
// Component.
//

export const ProductFooter: FC<ProductFooterProps> = props => {
  const { product } = props
  const { t, localize } = useLocale()

  return (
    <Footer>
      <Home to={localize('/')}>{BRAND.name}</Home>
      <Product href="#overview">{product.name}</Product>
      <Link to={localize('/guide')}>{t('nav.guide')}</Link>
      <Link to={localize('/rfds')}>{t('nav.rfds')}</Link>
      <a href={BRAND.repoUrl}>{t('nav.github')}</a>
    </Footer>
  )
}
