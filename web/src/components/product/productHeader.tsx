import { useState, type FC } from 'react'
import { Collapsible } from '@base-ui/react/collapsible'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useLocale } from '../../i18n'
import type { StandaloneProduct } from '../../products'
import { AppearanceSwitch } from '../appearanceSwitch'
import { ProductGlyph } from './productGlyph'

//
// Props.
//

interface ProductHeaderProps {
  readonly product: StandaloneProduct
}

//
// Style.
//

const Bar = tiwi.header`
  sticky
  top-0
  z-30
  bg-surface-1/85
  backdrop-blur-xl
  shadow-[0_1px_var(--color-line-0)]
`

const Row = tiwi.div`
  product-width
  flex
  h-16
  items-center
  gap-3
  md:gap-6
`

const Home = tiwi(Link)`
  text-sm
  font-medium
  text-secondary
  hover:text-primary
`

const Slash = tiwi.span`
  text-lg
  text-tertiary
`

const Name = tiwi.a`
  me-auto
  text-xl
  font-semibold
  tracking-tight
`

const Nav = tiwi.nav`
  hidden
  items-center
  gap-6
  lg:flex
`

const SectionLink = tiwi.a`
  flex
  min-h-11
  items-center
  text-sm
  font-medium
  text-primary
  hover:underline
  underline-offset-4
  lg:text-xs
`

const Download = tiwi.a`
  product-action
  px-4
  py-2
  text-xs
`

const Menu = tiwi(Collapsible.Root)`
  lg:hidden
`

const Trigger = tiwi(Collapsible.Trigger)`
  -me-2
  grid
  size-10
  place-items-center
  rounded-full
  hover:bg-fill-2
  data-[panel-open]:rotate-180
`

const Panel = tiwi(Collapsible.Panel)`
  absolute
  inset-x-0
  top-full
  bg-surface-1
  px-5
  pt-2
  pb-6
  shadow-xl
`

//
// Component.
//

export const ProductHeader: FC<ProductHeaderProps> = props => {
  const { product } = props
  const { t, localize } = useLocale()
  const [isOpen, setIsOpen] = useState(false)
  const close = () => setIsOpen(false)

  const links = product.sections.map(section => (
    <SectionLink key={section.href} href={section.href} onClick={close}>
      {t(section.label)}
    </SectionLink>
  ))

  return (
    <Bar
      onKeyDown={event => {
        if (event.key === 'Escape') {
          close()
        }
      }}
      onBlur={event => {
        if (!event.currentTarget.contains(event.relatedTarget)) {
          close()
        }
      }}
    >
      <Row>
        <Home to={localize('/')}>{BRAND.name}</Home>
        <Slash aria-hidden="true">/</Slash>
        <Name href="#overview" onClick={close}>{product.name}</Name>
        <Nav aria-label={t('shell.primaryNav')}>
          {links}
          <AppearanceSwitch isCompact />
        </Nav>
        <Download href="#download" onClick={close}>{t('product.download')}</Download>
        <Menu open={isOpen} onOpenChange={setIsOpen}>
          <Trigger aria-label={t(isOpen ? 'shell.closeMenu' : 'shell.openMenu')}>
            <ProductGlyph name="down" />
          </Trigger>
          <Panel>
            <nav aria-label={t('shell.mobileNav')}>{links}</nav>
            <AppearanceSwitch isFullWidth />
          </Panel>
        </Menu>
      </Row>
    </Bar>
  )
}
