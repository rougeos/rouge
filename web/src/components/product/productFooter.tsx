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

const Footer = tiwi.footer`product-footer`
const Row = tiwi.div`product-container`
const Identity = tiwi.a`product-wordmark`

//
// Component.
//

export const ProductFooter: FC<ProductFooterProps> = props => {
  const { product } = props
  const { t, localize } = useLocale()

  return (
    <Footer>
      <Row>
        <Identity href="#overview">
          <img src={product.icon} width={24} height={24} alt="" />
          {product.name}
        </Identity>
        <Link to={localize('/')}>{BRAND.name}</Link>
        <Link to={localize('/guide')}>{t('nav.guide')}</Link>
        <Link to={localize('/rfds')}>{t('nav.rfds')}</Link>
        <a href={BRAND.repoUrl}>{t('nav.github')}</a>
        <a href={`${BRAND.repoUrl}/blob/main/LICENSE`}>{t('product.license', { license: BRAND.license })}</a>
        <a href={`${BRAND.repoUrl}/releases`}>{t('product.releases')}</a>
      </Row>
    </Footer>
  )
}
