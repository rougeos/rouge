import type { FC } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { useLocale } from '../i18n'

//
// Props.
//

interface SiteFooterProps {
  readonly isCompact?: boolean
}

//
// Style.
//

const Container = tiwi.footer`
  border-t
  border-line-0
  bg-surface-2
`

const Inner = tiwi.div`
  mx-auto
  max-w-5xl
  px-4
  py-10
  sm:px-6
  sm:py-12

  ${{
    compact: `
      py-8
    `,
  }}
`

const TopGrid = tiwi.div`
  grid
  gap-8
  sm:gap-10
  md:grid-cols-12
`

const BrandColumn = tiwi.div`
  space-y-3
  md:col-span-5
`

const BrandName = tiwi.p`
  text-sm
  font-semibold
  text-primary
`

const BrandSummary = tiwi.p`
  max-w-sm
  text-xs
  leading-relaxed
  text-secondary
`

const ColumnsGrid = tiwi.div`
  grid
  grid-cols-2
  gap-8
  sm:grid-cols-3
  md:col-span-7
`

const LinkColumn = tiwi.div`
  space-y-3
`

const ColumnHeading = tiwi.h2`
  text-xs
  font-semibold
  text-primary
`

const LinkList = tiwi.ul`
  space-y-1
  sm:space-y-2
`

const LinkItem = tiwi.li`
  text-xs
`

const InternalLink = tiwi(Link)`
  inline-flex
  min-h-9
  items-center
  rounded-sm
  text-secondary
  transition-colors
  hover:text-primary
  sm:min-h-0

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const ExternalLink = tiwi.a`
  inline-flex
  min-h-9
  items-center
  rounded-sm
  text-secondary
  transition-colors
  hover:text-primary
  sm:min-h-0

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const BottomBar = tiwi.div`
  mt-8
  flex
  flex-wrap
  items-center
  justify-between
  gap-x-6
  gap-y-2
  border-t
  border-line-0
  pt-6
  text-xs
  text-secondary
  sm:mt-10
`

const LicenseLink = tiwi(InternalLink)`
  flex-wrap
  gap-x-4
  text-code-xs
  text-secondary-solid
`

//
// Component.
//

export const SiteFooter: FC<SiteFooterProps> = props => {
  const { isCompact } = props
  const { t, localize } = useLocale()

  return (
    <Container>
      <Inner $compact={isCompact}>
        <TopGrid>
          <BrandColumn>
            <BrandName>{BRAND.name}</BrandName>
            <BrandSummary>{t('brand.tagline')}</BrandSummary>
          </BrandColumn>

          <ColumnsGrid>
            {BRAND.footerColumns.map(column => (
              <LinkColumn key={column.headingKey}>
                <ColumnHeading>{t(column.headingKey)}</ColumnHeading>
                <LinkList>
                  {column.links.map(link => (
                    <LinkItem key={link.href}>
                      {link.isExternal || link.href.startsWith('/api/') ? (
                        <ExternalLink
                          href={link.href}
                          target={link.isExternal ? '_blank' : undefined}
                          rel={link.isExternal ? 'noreferrer' : undefined}
                        >
                          {t(link.labelKey)}
                        </ExternalLink>
                      ) : (
                        <InternalLink to={localize(link.href)}>{t(link.labelKey)}</InternalLink>
                      )}
                    </LinkItem>
                  ))}
                </LinkList>
              </LinkColumn>
            ))}
          </ColumnsGrid>
        </TopGrid>

        <BottomBar>
          <span>
            {BRAND.name} &middot; {t('footer.statusNote')}
          </span>
          <LicenseLink to={localize('/rfds/D477')}>
            <span>{t('footer.defaultLicense', { license: BRAND.license })}</span>
            <span>{t('footer.kitLicense', { license: BRAND.frameworkLicense })}</span>
          </LicenseLink>
        </BottomBar>
      </Inner>
    </Container>
  )
}
