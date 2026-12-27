import type { FC } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useLocale } from '../../i18n'
import type { StandaloneProduct } from '../../products'
import { ProductGlyph } from './productGlyph'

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
  gap-x-6
  gap-y-3
  py-8
  text-xs
  font-medium
  text-secondary
  [&_a:hover]:text-primary
  [&_a:hover]:underline
`

const Identity = tiwi.a`
  me-auto
  flex
  w-full
  items-center
  gap-2
  text-base
  font-semibold
  tracking-tight
  text-primary
  sm:w-auto
`

const Family = tiwi(Link)`
  inline-flex
  items-center
  gap-1
`

//
// Component.
//

export const ProductFooter: FC<ProductFooterProps> = props => {
  const { product } = props
  const { localize, t } = useLocale()

  return (
    <Footer>
      <Identity href="#overview">
        <img src={product.icon} width={22} height={22} alt="" />
        {product.name}
      </Identity>
      <Family to={localize('/')}>
        <ProductGlyph name="arrow" size={14} />
        {BRAND.name}
      </Family>
      <Link to={localize('/guide')}>{t('nav.guide')}</Link>
      <Link to={localize('/rfds')}>{t('nav.rfds')}</Link>
      <a href={BRAND.repoUrl}>{t('nav.github')}</a>
    </Footer>
  )
}
