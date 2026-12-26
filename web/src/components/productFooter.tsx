import type { FC } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { useLocale } from '../i18n'
import type { StandaloneProduct } from '../products'

//
// Props.
//

interface ProductFooterProps {
  readonly product: StandaloneProduct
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

const ProductIdentity = tiwi.p`
  inline-flex
  items-center
  gap-2
  text-sm
  font-semibold
  text-primary
`

const ProductMarkDot = tiwi.span`
  h-2
  w-2
  shrink-0
  rounded-full
  bg-accent
`

const BrandSummary = tiwi.p`
  max-w-sm
  text-xs
  leading-relaxed
  text-secondary
`

const FamilyCtaRow = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-3
  pt-1
`

const FamilyPillLink = tiwi(Link)`
  inline-flex
  min-h-9
  items-center
  rounded-lg
  bg-accent-tint
  px-3
  py-1.5
  text-xs
  font-medium
  text-accent-ink
  transition-opacity
  motion-reduce:transition-none
  hover:opacity-85
  sm:min-h-0

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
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
  motion-reduce:transition-none
  hover:text-primary
  sm:min-h-0

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const AnchorLink = tiwi.a`
  inline-flex
  min-h-9
  items-center
  rounded-sm
  text-secondary
  transition-colors
  motion-reduce:transition-none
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

const MetaNote = tiwi.span`
  font-mono
  text-code-xs
  text-secondary-solid
`

//
// Component.
//

export const ProductFooter: FC<ProductFooterProps> = props => {
  const { product } = props
  const { t, localize } = useLocale()
  const productName = t(product.nameKey)

  return (
    <Container>
      <Inner>
        <TopGrid>
          <BrandColumn>
            <ProductIdentity>
              <ProductMarkDot aria-hidden="true" />
              <span>{productName}</span>
            </ProductIdentity>
            <BrandSummary>{t(product.footerSummaryKey, { brand: BRAND.name })}</BrandSummary>
            <FamilyCtaRow>
              <FamilyPillLink to={localize('/')}>
                {t('product.shell.backToOs', { brand: BRAND.name })}
              </FamilyPillLink>
            </FamilyCtaRow>
          </BrandColumn>

          <ColumnsGrid>
            <LinkColumn>
              <ColumnHeading>{productName}</ColumnHeading>
              <LinkList>
                {product.nav.map(item => (
                  <LinkItem key={item.href}>
                    {item.href.startsWith('#') ? (
                      <AnchorLink href={item.href}>{t(item.labelKey)}</AnchorLink>
                    ) : (
                      <InternalLink to={localize(item.href)}>{t(item.labelKey)}</InternalLink>
                    )}
                  </LinkItem>
                ))}
              </LinkList>
            </LinkColumn>

            <LinkColumn>
              <ColumnHeading>
                {t('product.shell.footerHeading.family', { brand: BRAND.name })}
              </ColumnHeading>
              <LinkList>
                <LinkItem>
                  <InternalLink to={localize('/')}>
                    {t('product.shell.footer.osHome', { brand: BRAND.name })}
                  </InternalLink>
                </LinkItem>
                <LinkItem>
                  <InternalLink to={localize('/guide')}>
                    {t('product.shell.footer.guide')}
                  </InternalLink>
                </LinkItem>
                <LinkItem>
                  <InternalLink to={localize('/rfds')}>
                    {t('product.shell.footer.rfds')}
                  </InternalLink>
                </LinkItem>
              </LinkList>
            </LinkColumn>

            <LinkColumn>
              <ColumnHeading>{t('product.shell.footerHeading.architecture')}</ColumnHeading>
              <LinkList>
                <LinkItem>
                  <InternalLink to={localize(`/rfds/${product.rfdId}`)}>
                    {t(product.rfdLabelKey)}
                  </InternalLink>
                </LinkItem>
                <LinkItem>
                  <InternalLink to={localize(`/rfds/${product.standaloneRfdId}`)}>
                    {t(product.standaloneRfdLabelKey)}
                  </InternalLink>
                </LinkItem>
                <LinkItem>
                  <AnchorLink href={BRAND.repoUrl} target="_blank" rel="noreferrer">
                    {t('product.shell.footer.github')}
                  </AnchorLink>
                </LinkItem>
              </LinkList>
            </LinkColumn>
          </ColumnsGrid>
        </TopGrid>

        <BottomBar>
          <span>
            {t('product.shell.footer.byline', { product: productName, brand: BRAND.name })}{' '}
            &middot; {t(product.statusNoteKey)}
          </span>
          <MetaNote>
            {BRAND.domain} &middot; {BRAND.license}
          </MetaNote>
        </BottomBar>
      </Inner>
    </Container>
  )
}
