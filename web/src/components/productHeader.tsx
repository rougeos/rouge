import type { FC } from 'react'
import { useEffect, useState } from 'react'
import { Collapsible } from '@base-ui/react/collapsible'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { stripLocalePrefix, useLocale } from '../i18n'
import type { StandaloneProduct } from '../products'
import { AppearanceSwitch } from './appearanceSwitch'

//
// Props.
//

interface ProductHeaderProps {
  readonly product: StandaloneProduct
  readonly activePath: string
}

//
// Style.
//

const Bar = tiwi.header`
  sticky
  top-0
  z-chrome
  border-b
  border-line-0
  bg-material
  backdrop-material
`

const Inner = tiwi.div`
  mx-auto
  flex
  h-14
  max-w-5xl
  items-center
  justify-between
  gap-4
  px-4
  sm:px-6
`

const BrandGroup = tiwi.div`
  flex
  min-w-0
  items-center
  gap-5
`

const Breadcrumb = tiwi.nav`
  flex
  min-w-0
  items-center
  gap-1
`

const FamilyLink = tiwi(Link)`
  inline-flex
  min-h-11
  items-center
  rounded-md
  px-1.5
  text-sm
  font-medium
  text-secondary
  transition-colors
  motion-reduce:transition-none
  hover:bg-fill-1
  hover:text-primary
  md:min-h-0
  md:py-1

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const BreadcrumbSeparator = tiwi.span`
  select-none
  text-sm
  text-tertiary
`

const ProductWordmark = tiwi(Link)`
  inline-flex
  min-h-11
  items-center
  gap-2
  rounded-md
  px-1.5
  text-sm
  font-semibold
  text-primary
  transition-colors
  motion-reduce:transition-none
  hover:bg-fill-1
  md:min-h-0
  md:py-1

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const ProductMarkDot = tiwi.span`
  h-2.5
  w-2.5
  shrink-0
  rounded-full
  bg-accent
`

const DesktopNav = tiwi.nav`
  hidden
  items-center
  gap-1
  md:flex
`

const DesktopInternalLink = tiwi(Link)`
  inline-flex
  items-center
  rounded-lg
  px-2.5
  py-1.5
  text-xs
  font-medium
  text-secondary
  transition-colors
  motion-reduce:transition-none
  hover:bg-fill-1
  hover:text-primary

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring

  ${{
    active: `
      bg-accent-tint
      text-accent-ink
      hover:bg-accent-tint
    `,
  }}
`

const DesktopAnchorLink = tiwi.a`
  inline-flex
  items-center
  rounded-lg
  px-2.5
  py-1.5
  text-xs
  font-medium
  text-secondary
  transition-colors
  motion-reduce:transition-none
  hover:bg-fill-1
  hover:text-primary

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const DesktopControls = tiwi.div`
  hidden
  items-center
  gap-3
  md:flex
`

const MenuTrigger = tiwi(Collapsible.Trigger)`
  inline-flex
  h-11
  w-11
  items-center
  justify-center
  rounded-lg
  text-primary
  transition-colors
  motion-reduce:transition-none
  hover:bg-fill-1
  active:bg-fill-2
  md:hidden

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const MenuIcon = tiwi.svg`
  h-5
  w-5
`

const MobilePanel = tiwi(Collapsible.Panel)`
  border-t
  border-line-0
  bg-surface-1
  px-4
  pb-5
  pt-3
  shadow-menu
  md:hidden
`

const MobileNav = tiwi.nav`
  flex
  flex-col
  gap-1
`

const MobileInternalLink = tiwi(Link)`
  flex
  min-h-11
  items-center
  rounded-lg
  px-3
  py-2.5
  text-sm
  font-medium
  text-secondary
  transition-colors
  motion-reduce:transition-none
  hover:bg-fill-1
  hover:text-primary

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring

  ${{
    active: `
      bg-accent-tint
      text-accent-ink
      hover:bg-accent-tint
    `,
  }}
`

const MobileAnchorLink = tiwi.a`
  flex
  min-h-11
  items-center
  rounded-lg
  px-3
  py-2.5
  text-sm
  font-medium
  text-secondary
  transition-colors
  motion-reduce:transition-none
  hover:bg-fill-1
  hover:text-primary

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const MobileFamilySection = tiwi.div`
  mt-3
  border-t
  border-line-0
  pt-3
`

const MobileAppearanceSection = tiwi.div`
  mt-3
  space-y-2
  border-t
  border-line-0
  pt-4
`

const MobileAppearanceLabel = tiwi.p`
  px-1
  text-xs
  font-medium
  text-secondary
`

//
// Component.
//

function isProductLinkActive(activePath: string, href: string, productRoute: string): boolean {
  if (href.startsWith('#')) {
    return false
  }
  const cleanActive = stripLocalePrefix(activePath)
  if (href === productRoute) {
    return cleanActive === productRoute
  }
  return cleanActive === href || cleanActive.startsWith(`${href}/`)
}

export const ProductHeader: FC<ProductHeaderProps> = props => {
  const { product, activePath } = props
  const { t, localize } = useLocale()
  const [isMenuOpen, setIsMenuOpen] = useState(false)
  const productName = t(product.nameKey)

  useEffect(() => {
    setIsMenuOpen(false)
  }, [activePath])

  useEffect(() => {
    if (!isMenuOpen) {
      return
    }
    const handleKeyDown = (event: KeyboardEvent): void => {
      if (event.key === 'Escape') {
        setIsMenuOpen(false)
      }
    }
    window.addEventListener('keydown', handleKeyDown)
    return () => {
      window.removeEventListener('keydown', handleKeyDown)
    }
  }, [isMenuOpen])

  return (
    <Bar>
      <Collapsible.Root open={isMenuOpen} onOpenChange={setIsMenuOpen}>
        <Inner>
          <BrandGroup>
            <Breadcrumb aria-label={t('product.shell.breadcrumbLabel')}>
              <FamilyLink to={localize('/')}>{BRAND.name}</FamilyLink>
              <BreadcrumbSeparator aria-hidden="true">/</BreadcrumbSeparator>
              <ProductWordmark to={localize(product.route)}>
                <ProductMarkDot aria-hidden="true" />
                <span>{productName}</span>
              </ProductWordmark>
            </Breadcrumb>

            <DesktopNav aria-label={t('product.shell.productNav', { product: productName })}>
              {product.nav.map(item => {
                if (item.isExternal) {
                  return (
                    <DesktopAnchorLink
                      key={item.href}
                      href={item.href}
                      target="_blank"
                      rel="noreferrer"
                    >
                      {t(item.labelKey)}
                    </DesktopAnchorLink>
                  )
                }

                if (item.href.startsWith('#')) {
                  return (
                    <DesktopAnchorLink key={item.href} href={item.href}>
                      {t(item.labelKey)}
                    </DesktopAnchorLink>
                  )
                }

                const isActive = isProductLinkActive(activePath, item.href, product.route)

                return (
                  <DesktopInternalLink
                    key={item.href}
                    to={localize(item.href)}
                    $active={isActive}
                    aria-current={isActive ? 'page' : undefined}
                  >
                    {t(item.labelKey)}
                  </DesktopInternalLink>
                )
              })}
            </DesktopNav>
          </BrandGroup>

          <DesktopControls>
            <AppearanceSwitch />
          </DesktopControls>

          <MenuTrigger aria-label={isMenuOpen ? t('shell.closeMenu') : t('shell.openMenu')}>
            <MenuIcon
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth={1.75}
              strokeLinecap="round"
              aria-hidden="true"
            >
              {isMenuOpen ? (
                <>
                  <line x1="6" y1="6" x2="18" y2="18" />
                  <line x1="18" y1="6" x2="6" y2="18" />
                </>
              ) : (
                <>
                  <line x1="4" y1="8" x2="20" y2="8" />
                  <line x1="4" y1="16" x2="20" y2="16" />
                </>
              )}
            </MenuIcon>
          </MenuTrigger>
        </Inner>

        <MobilePanel>
          <MobileNav aria-label={t('product.shell.mobileNav', { product: productName })}>
            {product.nav.map(item => {
              if (item.isExternal) {
                return (
                  <MobileAnchorLink
                    key={item.href}
                    href={item.href}
                    target="_blank"
                    rel="noreferrer"
                    onClick={() => setIsMenuOpen(false)}
                  >
                    {t(item.labelKey)}
                  </MobileAnchorLink>
                )
              }

              if (item.href.startsWith('#')) {
                return (
                  <MobileAnchorLink
                    key={item.href}
                    href={item.href}
                    onClick={() => setIsMenuOpen(false)}
                  >
                    {t(item.labelKey)}
                  </MobileAnchorLink>
                )
              }

              const isActive = isProductLinkActive(activePath, item.href, product.route)

              return (
                <MobileInternalLink
                  key={item.href}
                  to={localize(item.href)}
                  $active={isActive}
                  aria-current={isActive ? 'page' : undefined}
                  onClick={() => setIsMenuOpen(false)}
                >
                  {t(item.labelKey)}
                </MobileInternalLink>
              )
            })}
          </MobileNav>

          <MobileFamilySection>
            <MobileInternalLink to={localize('/')} onClick={() => setIsMenuOpen(false)}>
              {t('product.shell.backToOs', { brand: BRAND.name })}
            </MobileInternalLink>
          </MobileFamilySection>

          <MobileAppearanceSection>
            <MobileAppearanceLabel>{t('shell.appearanceGroup')}</MobileAppearanceLabel>
            <AppearanceSwitch isFullWidth />
          </MobileAppearanceSection>
        </MobilePanel>
      </Collapsible.Root>
    </Bar>
  )
}
