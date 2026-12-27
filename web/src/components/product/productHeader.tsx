import { useEffect, useState, type FC } from 'react'
import { Collapsible } from '@base-ui/react/collapsible'
import { Toggle } from '@base-ui/react/toggle'
import { ToggleGroup } from '@base-ui/react/toggle-group'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useLocale } from '../../i18n'
import { APPEARANCE_OPTIONS, useAppearance } from '../../lib/appearance'
import type { StandaloneProduct } from '../../products'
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
  z-40
  border-b
  border-line-1
  bg-surface-1/85
  backdrop-blur-[20px]
`

const Row = tiwi.div`
  product-width
  flex
  h-[51px]
  items-center
  gap-2
  lg:grid
  lg:h-[55px]
  lg:grid-cols-[1fr_auto_1fr]
`

const Identity = tiwi.div`
  me-auto
  flex
  items-center
  gap-4
`

const Wordmark = tiwi.a`
  flex
  h-11
  items-center
  gap-2
  text-[19px]
  font-[680]
  tracking-[-0.045em]
`

const Family = tiwi(Link)`
  inline-flex
  items-center
  gap-1
  rounded-full
  bg-fill-1
  px-2.5
  py-1.5
  text-xs
  font-medium
  text-secondary
  hover:bg-fill-2
  hover:text-primary
  ${{
    desktop: `hidden lg:inline-flex`,
  }}
`

const Nav = tiwi.nav`
  hidden
  h-full
  items-stretch
  gap-[clamp(20px,2.3vw,36px)]
  lg:flex
`

const SectionLink = tiwi.a`
  relative
  flex
  min-h-11
  items-center
  font-medium
  text-secondary
  hover:text-primary
  aria-[current]:text-primary
  lg:text-xs
  lg:aria-[current]:after:absolute
  lg:aria-[current]:after:inset-x-0
  lg:aria-[current]:after:bottom-0
  lg:aria-[current]:after:h-0.5
  lg:aria-[current]:after:bg-accent
`

const Actions = tiwi.div`
  flex
  items-center
  justify-end
  gap-4
`

const Modes = tiwi(ToggleGroup)`
  flex
  items-center
  rounded-full
  bg-fill-2
  p-0.5
  ${{
    desktop: `hidden lg:flex`,
  }}
`

const Mode = tiwi(Toggle)`
  flex
  min-h-10
  flex-1
  items-center
  justify-center
  gap-2
  rounded-full
  text-xs
  font-medium
  text-secondary
  hover:text-primary
  data-[pressed]:bg-material-segment
  data-[pressed]:text-primary
  data-[pressed]:shadow-sm
  lg:h-7
  lg:min-h-0
  lg:w-8
`

const Download = tiwi.a`
  product-action
  h-8
  px-4
  text-xs
`

const Menu = tiwi(Collapsible.Root)`
  lg:hidden
`

const Trigger = tiwi(Collapsible.Trigger)`
  -me-2
  grid
  size-11
  place-items-center
  data-[panel-open]:rotate-180
`

const Panel = tiwi(Collapsible.Panel)`
  absolute
  inset-x-0
  top-full
  max-h-[calc(100dvh-52px)]
  overflow-y-auto
  bg-surface-1
  px-[5%]
  pt-2
  pb-6
  shadow-xl
`

const MobileRow = tiwi.div`
  my-4
  flex
  items-center
  justify-between
  border-t
  border-line-1
  pt-4
  text-sm
  font-medium
`

//
// Component.
//

export const ProductHeader: FC<ProductHeaderProps> = props => {
  const { product } = props
  const { t, localize } = useLocale()
  const [isOpen, setIsOpen] = useState(false)
  const [active, setActive] = useState<string | undefined>(product.sections[0]?.href)
  const [appearance, setAppearance] = useAppearance()
  const close = () => setIsOpen(false)

  useEffect(() => {
    const update = () => {
      const marker = window.innerHeight * 0.28
      const current = product.sections.find(section => {
        const bounds = document.getElementById(section.href.slice(1))?.getBoundingClientRect()
        return bounds && bounds.top <= marker && bounds.bottom > marker
      })
      setActive(current?.href)
    }
    update()
    window.addEventListener('scroll', update, { passive: true })
    window.addEventListener('resize', update)
    return () => {
      window.removeEventListener('scroll', update)
      window.removeEventListener('resize', update)
    }
  }, [product])

  const modes = (isDesktop: boolean) => (
    <Modes
      aria-label={t('shell.appearanceGroup')}
      value={[appearance]}
      $desktop={isDesktop}
      onValueChange={values => {
        const choice = APPEARANCE_OPTIONS.find(option => option === values[0])
        if (choice) {
          setAppearance(choice)
        }
      }}
    >
      {APPEARANCE_OPTIONS.map(option => {
        const label = t(`shell.appearance.${option}`)
        return (
          <Mode key={option} value={option} aria-label={label} title={label}>
            <ProductGlyph name={option} size={15} />
            {!isDesktop && label}
          </Mode>
        )
      })}
    </Modes>
  )

  const links = (isMobile: boolean) => product.sections.map(section => (
    isMobile && section.href === '#download' ? undefined :
    <SectionLink
      key={section.href}
      href={section.href}
      aria-current={active === section.href ? 'location' : undefined}
      onClick={close}
    >
      {t(section.label)}
    </SectionLink>
  ))

  return (
    <Bar
      onBlur={event => {
        if (!event.currentTarget.contains(event.relatedTarget)) {
          close()
        }
      }}
      onKeyDown={event => {
        if (isOpen && event.key === 'Escape') {
          event.currentTarget.querySelector<HTMLElement>('[aria-expanded="true"]')?.focus()
          close()
        }
      }}
    >
      <Row>
        <Identity>
          <Wordmark href="#overview" onClick={close}>
            <img src={product.icon} width={24} height={24} alt="" />
            {product.name}
          </Wordmark>
          <Family to={localize('/')} $desktop>
            <ProductGlyph name="arrow" size={14} />
            {BRAND.name}
          </Family>
        </Identity>
        <Nav aria-label={t('shell.primaryNav')}>{links(false)}</Nav>
        <Actions>
          {modes(true)}
          <Download href="#download" onClick={close}>{t('product.download')}</Download>
        </Actions>
        <Menu open={isOpen} onOpenChange={setIsOpen}>
          <Trigger aria-label={t(isOpen ? 'shell.closeMenu' : 'shell.openMenu')}>
            <ProductGlyph name="down" size={20} />
          </Trigger>
          <Panel>
            <nav aria-label={t('shell.mobileNav')}>{links(true)}</nav>
            <MobileRow>
              <Family to={localize('/')}>
                <ProductGlyph name="arrow" size={14} />
                {BRAND.name}
              </Family>
              {t('shell.appearanceGroup')}
            </MobileRow>
            {modes(false)}
          </Panel>
        </Menu>
      </Row>
    </Bar>
  )
}
