import { useEffect, useState, type FC } from 'react'
import { Collapsible } from '@base-ui/react/collapsible'
import { Button } from '@base-ui/react/button'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useLocale } from '../../i18n'
import { useAppearance } from '../../lib/appearance'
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

const Bar = tiwi.header`product-bar`
const Inner = tiwi.div`
  product-container
  product-bar-inner
`
const Identity = tiwi.div`product-identity`
const Wordmark = tiwi.a`product-wordmark`
const Back = tiwi(Link)`product-back`
const Links = tiwi.nav`product-links`
const Actions = tiwi.div`product-actions`
const Appearance = tiwi(Button)`product-mode`
const Pill = tiwi.a`product-pill`
const Mobile = tiwi(Collapsible.Root)`product-mobile`
const Trigger = tiwi(Collapsible.Trigger)`product-wordmark`
const Drawer = tiwi(Collapsible.Panel)`product-drawer`
const Symbol = tiwi.svg`shrink-0`

//
// Component.
//

export const ProductHeader: FC<ProductHeaderProps> = props => {
  const { product } = props
  const { t, localize } = useLocale()
  const [appearance, setAppearance] = useAppearance()
  const [isSystemDark, setIsSystemDark] = useState(false)
  const [isOpen, setIsOpen] = useState(false)
  const [isScrolled, setIsScrolled] = useState(false)
  const [isObsidian, setIsObsidian] = useState(false)
  const isDark = appearance === 'system' ? isSystemDark : appearance === 'dark'
  const mode = isDark ? 'light' : 'dark'
  const close = () => setIsOpen(false)

  useEffect(() => {
    const scheme = matchMedia('(prefers-color-scheme: dark)')
    const update = () => setIsSystemDark(scheme.matches)
    const scroll = () => setIsScrolled(window.scrollY > 8)
    let observer: IntersectionObserver
    const observe = () => {
      observer?.disconnect()
      observer = new IntersectionObserver(entries => setIsObsidian(entries.some(entry => entry.isIntersecting)), {
        rootMargin: `0px 0px -${Math.max(0, innerHeight - 48)}px 0px`,
      })
      document.querySelectorAll('main [data-tone="obsidian"]').forEach(node => observer.observe(node))
      if (innerWidth >= 768) {
        setIsOpen(false)
      }
    }
    update()
    scroll()
    observe()
    scheme.addEventListener('change', update)
    window.addEventListener('scroll', scroll, { passive: true })
    window.addEventListener('resize', observe)
    return () => {
      observer.disconnect()
      scheme.removeEventListener('change', update)
      window.removeEventListener('scroll', scroll)
      window.removeEventListener('resize', observe)
    }
  }, [product])

  const links = product.sections.map(section => (
    <a key={section.href} href={section.href} onClick={close}>{t(section.label)}</a>
  ))

  return (
    <Bar
      data-scrolled={isScrolled}
      data-tone={isObsidian ? 'obsidian' : undefined}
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
      <Inner>
        <Identity>
          <Wordmark href="#overview">
            <img src={product.icon} width={24} height={24} alt="" />
            {product.name}
          </Wordmark>
          <Mobile open={isOpen} onOpenChange={setIsOpen}>
            <Trigger aria-label={t(isOpen ? 'shell.closeMenu' : 'shell.openMenu')}>
              <img src={product.icon} width={24} height={24} alt="" />
              {product.name}
              <ProductGlyph name="down" size={14} />
            </Trigger>
            <Drawer>
              <nav aria-label={t('shell.mobileNav')}>{links}</nav>
            </Drawer>
          </Mobile>
          <Back to={localize('/')} onClick={close}>
            <span aria-hidden="true">←</span> {BRAND.name}
          </Back>
        </Identity>
        <Links aria-label={t('shell.primaryNav')}>{links}</Links>
        <Actions>
          <Appearance
            aria-label={t(`shell.appearance.${mode}`)}
            title={t(`shell.appearance.${mode}`)}
            onClick={() => setAppearance(mode)}
          >
            <Symbol aria-hidden="true" width="16" height="16" viewBox="0 0 16 16" fill="none"
              stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
              {isDark ? (
                <>
                  <circle cx="8" cy="8" r="3" />
                  <path d="M8 1v1m0 12v1M1 8h1m12 0h1M3 3l.8.8m8.4 8.4.8.8M3 13l.8-.8m8.4-8.4L13 3" />
                </>
              ) : <path d="M14 9.5A6.2 6.2 0 0 1 6.5 2 6.25 6.25 0 1 0 14 9.5Z" />}
            </Symbol>
          </Appearance>
          <Pill href="#get" onClick={close}>{t('product.get', { product: product.name })}</Pill>
        </Actions>
      </Inner>
    </Bar>
  )
}
