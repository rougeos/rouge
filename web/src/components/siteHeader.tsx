import { useEffect, useRef, useState, type FC } from 'react'
import { Drawer } from '@base-ui/react/drawer'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { stripLocalePrefix, useLocale } from '../i18n'
import { AppearanceSwitch } from './appearanceSwitch'
import { SiteArrow } from './siteArrow'

//
// Props.
//

interface SiteHeaderProps {
  readonly activePath: string
}

//
// Style.
//

const Bar = tiwi.header`
  site-chrome
  site-bar
  sticky
  top-0
  z-30
  border-b
  border-line-0
  backdrop-blur-[20px]
`

const Inner = tiwi.div`
  site-frame
  grid
  h-[51px]
  grid-cols-[1fr_auto]
  items-center
  md:grid-cols-[1fr_auto_1fr]
`

const Wordmark = tiwi(Link)`
  site-focus
  inline-flex
  items-center
  justify-self-start
  gap-2
  min-h-11
  text-lg
  font-semibold
  tracking-[-0.045em]
  text-primary
`

const Mark = tiwi.svg`
  size-[23px]
  fill-accent
`

const DesktopNav = tiwi.nav`
  hidden
  h-full
  items-stretch
  gap-8
  md:flex
`

const SectionLink = tiwi(Link)`
  site-focus
  relative
  flex
  items-center
  text-xs
  font-medium
  text-secondary
  hover:text-primary
  md:focus-visible:-outline-offset-2

  ${{
    active: `
      text-primary
      after:absolute
      after:inset-x-0
      after:-bottom-px
      after:h-0.5
      after:bg-accent
    `,
  }}
`

const Actions = tiwi.div`
  -me-3
  flex
  items-center
  justify-self-end
  md:-me-2
  md:gap-3
`

const Repository = tiwi.a`
  site-focus
  hidden
  items-center
  gap-1
  text-xs
  font-medium
  text-secondary
  hover:text-primary
  md:inline-flex
`

const Divider = tiwi.div`
  hidden
  h-4
  border-s
  border-line-1
  md:block
`

const MenuTrigger = tiwi(Drawer.Trigger)`
  site-focus
  grid
  size-11
  place-items-center
  md:hidden
`

const MenuIcon = tiwi.svg`
  size-5
`

const Scrim = tiwi(Drawer.Backdrop)`
  fixed
  inset-0
  z-40
  bg-scrim
`

const Viewport = tiwi(Drawer.Viewport)`
  fixed
  inset-0
  z-50
`

const Sheet = tiwi(Drawer.Popup)`
  site-chrome
  max-h-dvh
  overflow-y-auto
  border-b
  border-line-0
  bg-material
  backdrop-blur-[20px]
  outline-none
  [transform:translateY(var(--drawer-swipe-movement-y,0px))]
  transition-transform
  data-starting-style:-translate-y-full
  data-ending-style:-translate-y-full
  data-swiping:transition-none
  motion-reduce:transition-none
`

const SheetBar = tiwi.div`
  site-frame
  flex
  h-[52px]
  items-center
  justify-between
  border-b
  border-line-0
`

const MenuTitle = tiwi(Drawer.Title)`
  text-base
  font-semibold
  tracking-tight
`

const Close = tiwi(Drawer.Close)`
  site-focus
  -me-3
  grid
  size-11
  place-items-center
`

const MobileNav = tiwi.nav`
  site-frame
  grid
  pt-4
  pb-7
`

const MobileLink = tiwi(Link)`
  site-focus
  flex
  min-h-14
  items-center
  justify-between
  text-xl
  font-medium
  tracking-tight
  text-primary

  ${{
    active: `
      after:h-0.5
      after:w-5
      after:bg-accent
    `,
  }}
`

const MobileRepository = tiwi.a`
  site-focus
  mt-3
  flex
  min-h-14
  items-center
  gap-1
  border-t
  border-line-0
  pt-3
  text-sm
  font-medium
  text-secondary
`

//
// Component.
//

export const SiteHeader: FC<SiteHeaderProps> = props => {
  const { activePath } = props
  const { t, localize } = useLocale()
  const [isMenuOpen, setIsMenuOpen] = useState(false)
  const path = stripLocalePrefix(activePath)
  const bar = useRef<HTMLElement>(null)
  const links = BRAND.nav.filter(item => !item.isExternal)
  const external = BRAND.nav.filter(item => item.isExternal)
  const isActive = (href: string) => path === href || (href !== '/' && path.startsWith(`${href}/`))

  useEffect(() => {
    setIsMenuOpen(false)
  }, [activePath])

  useEffect(() => {
    const desktop = window.matchMedia('(min-width: 48rem)')
    const closeOnResize = () => {
      if (desktop.matches) {
        setIsMenuOpen(false)
      }
    }
    desktop.addEventListener('change', closeOnResize)
    return () => desktop.removeEventListener('change', closeOnResize)
  }, [])

  useEffect(() => {
    const header = bar.current
    if (!header || path !== '/') {
      return
    }

    // A single sampled edge works in both directions, including jumps past the whole section.
    const updateTone = () => {
      const bounds = document.querySelector('[data-header-tone="obsidian"]')?.getBoundingClientRect()
      const tone = bounds && bounds.top <= 24 && bounds.bottom > 24 ? 'obsidian' : 'auto'
      if (header.dataset.tone !== tone) {
        header.dataset.tone = tone
      }
    }
    const resize = new ResizeObserver(updateTone)
    resize.observe(document.body)
    window.addEventListener('resize', updateTone)
    window.addEventListener('scroll', updateTone, { passive: true })
    updateTone()
    return () => {
      resize.disconnect()
      window.removeEventListener('resize', updateTone)
      window.removeEventListener('scroll', updateTone)
      delete header.dataset.tone
    }
  }, [path])

  return (
    <Bar ref={bar}>
      <Inner>
        <Wordmark to={localize('/')}>
          <Mark viewBox="0 0 24 24" aria-hidden="true">
            <path d="M2 2h12a7 7 0 0 1 1.8 13.76L22 22h-7l-6-6v-5h5a2 2 0 0 0 0-4H2Z" />
            <path d="M2 9h5v8l-5 5Z" />
          </Mark>
          {BRAND.name}
        </Wordmark>
        <DesktopNav aria-label={t('shell.primaryNav')}>
          {links.map(item => (
            <SectionLink
              key={item.href}
              to={localize(item.href)}
              aria-current={isActive(item.href) ? 'page' : undefined}
              $active={isActive(item.href)}
            >
              {t(item.labelKey)}
            </SectionLink>
          ))}
        </DesktopNav>
        <Actions>
          {external.map(item => (
            <Repository key={item.href} href={item.href} target="_blank" rel="noreferrer">
              {t(item.labelKey)}
              <SiteArrow direction="external" />
            </Repository>
          ))}
          <Divider aria-hidden="true" />
          <AppearanceSwitch />
          <Drawer.Root open={isMenuOpen} swipeDirection="up" onOpenChange={setIsMenuOpen}>
            <MenuTrigger aria-label={t('shell.openMenu')}>
              <MenuIcon viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" aria-hidden="true">
                <path d="M2 7h16M2 13h16" />
              </MenuIcon>
            </MenuTrigger>
            <Drawer.Portal>
              <Scrim />
              <Viewport>
                <Sheet>
                  <SheetBar>
                    <MenuTitle>{BRAND.name}</MenuTitle>
                    <Close aria-label={t('shell.closeMenu')}>
                      <MenuIcon viewBox="0 0 20 20" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" aria-hidden="true">
                        <path d="m4 4 12 12M16 4 4 16" />
                      </MenuIcon>
                    </Close>
                  </SheetBar>
                  <MobileNav aria-label={t('shell.mobileNav')}>
                    {links.map(item => (
                      <MobileLink
                        key={item.href}
                        to={localize(item.href)}
                        aria-current={isActive(item.href) ? 'page' : undefined}
                        $active={isActive(item.href)}
                        onClick={() => setIsMenuOpen(false)}
                      >
                        {t(item.labelKey)}
                      </MobileLink>
                    ))}
                    {external.map(item => (
                      <MobileRepository key={item.href} href={item.href} target="_blank" rel="noreferrer" onClick={() => setIsMenuOpen(false)}>
                        {t(item.labelKey)}
                        <SiteArrow direction="external" />
                      </MobileRepository>
                    ))}
                  </MobileNav>
                </Sheet>
              </Viewport>
            </Drawer.Portal>
          </Drawer.Root>
        </Actions>
      </Inner>
    </Bar>
  )
}
