import type { FC } from 'react'
import { Tabs } from '@base-ui/react/tabs'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { useLocale } from '../i18n'
import type { StandaloneProduct } from '../products'
import { Eyebrow } from './eyebrow'

//
// Props.
//

interface ProductDownloadCardProps {
  readonly product: StandaloneProduct
}

//
// Style.
//

const Wrapper = tiwi.div`
  space-y-6
  sm:space-y-8
`

const Intro = tiwi.div`
  max-w-2xl
  space-y-2.5
`

const Heading = tiwi.h2`
  text-2xl
  leading-tight
  font-semibold
  text-primary
  sm:text-3xl
`

const Lead = tiwi.p`
  text-sm
  leading-relaxed
  text-secondary
  sm:text-base
`

const Card = tiwi.div`
  overflow-hidden
  rounded-3xl
  border
  border-line-0
  bg-surface-1
  shadow-xs
`

const TabsRoot = tiwi(Tabs.Root)`
  flex
  flex-col
`

const PlatformBar = tiwi.div`
  border-b
  border-line-0
  bg-surface-2
  px-3
  py-2.5
  sm:px-5
  sm:py-3
`

const PlatformList = tiwi(Tabs.List)`
  flex
  flex-wrap
  items-center
  gap-1.5
`

const PlatformTab = tiwi(Tabs.Tab)`
  inline-flex
  min-h-11
  cursor-pointer
  items-center
  gap-2
  rounded-lg
  px-3.5
  py-2
  text-xs
  font-medium
  text-secondary
  transition-colors
  motion-reduce:transition-none
  hover:bg-fill-1
  hover:text-primary
  sm:min-h-9
  sm:px-3.5
  sm:py-1.5

  data-[active]:bg-accent-tint
  data-[active]:text-accent-ink

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const TabPanel = tiwi(Tabs.Panel)`
  p-5
  sm:p-7
`

const PanelLayout = tiwi.div`
  flex
  flex-col
  gap-6
  lg:flex-row
  lg:items-end
  lg:justify-between
`

const PanelDetails = tiwi.div`
  max-w-xl
  space-y-3.5
`

const PlatformHeader = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-2.5
`

const PlatformName = tiwi.h3`
  text-lg
  font-semibold
  text-primary
  sm:text-xl
`

const StatusBadge = tiwi.span`
  inline-flex
  items-center
  rounded-full
  px-2.5
  py-0.5
  text-xs
  font-medium

  ${{
    $defaultVariants: {
      tone: 'neutral',
    },
    tone: {
      accent: `
        bg-accent-tint
        text-accent-ink
      `,
      neutral: `
        border
        border-line-0
        bg-surface-2
        text-secondary
      `,
    },
  }}
`

const PlatformSummary = tiwi.p`
  text-sm
  leading-relaxed
  text-primary
`

const RequirementsBox = tiwi.div`
  space-y-1
  rounded-xl
  border
  border-line-0
  bg-surface-2
  px-3.5
  py-2.5
`

const RequirementsLabel = tiwi.p`
  text-xs
  font-medium
  text-secondary
`

const RequirementsValue = tiwi.p`
  font-mono
  text-code-xs
  text-primary
`

const PlatformNote = tiwi.p`
  text-xs
  leading-relaxed
  text-secondary
`

const Actions = tiwi.div`
  flex
  flex-col
  gap-2.5
  sm:flex-row
  sm:flex-wrap
  sm:items-center
  lg:shrink-0
`

const PrimaryExternalLink = tiwi.a`
  inline-flex
  min-h-11
  items-center
  justify-center
  rounded-lg
  bg-accent
  px-4
  py-2.5
  text-sm
  font-medium
  text-on-accent
  transition-colors
  motion-reduce:transition-none
  hover:bg-accent-hover
  active:bg-accent-active
  sm:min-h-10

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const PrimaryInternalLink = tiwi(Link)`
  inline-flex
  min-h-11
  items-center
  justify-center
  rounded-lg
  bg-accent
  px-4
  py-2.5
  text-sm
  font-medium
  text-on-accent
  transition-colors
  motion-reduce:transition-none
  hover:bg-accent-hover
  active:bg-accent-active
  sm:min-h-10

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const SecondaryInternalLink = tiwi(Link)`
  inline-flex
  min-h-11
  items-center
  justify-center
  rounded-lg
  border
  border-line-1
  bg-surface-2
  px-4
  py-2.5
  text-sm
  font-medium
  text-primary
  transition-colors
  motion-reduce:transition-none
  hover:bg-fill-2
  sm:min-h-10

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

//
// Component.
//

export const ProductDownloadCard: FC<ProductDownloadCardProps> = props => {
  const { product } = props
  const { t, localize } = useLocale()
  const productName = t(product.nameKey)
  const defaultPlatform = product.platforms[0]?.id ?? 'macos'

  return (
    <Wrapper>
      <Intro>
        <Eyebrow hasAccentDot>{t('product.download.eyebrow', { product: productName })}</Eyebrow>
        <Heading>{t('product.download.title', { product: productName })}</Heading>
        <Lead>{t('product.download.lead', { product: productName })}</Lead>
      </Intro>

      <Card>
        <TabsRoot defaultValue={defaultPlatform}>
          <PlatformBar>
            <PlatformList aria-label={t('product.download.platformListLabel')}>
              {product.platforms.map(platform => (
                <PlatformTab key={platform.id} value={platform.id}>
                  {t(platform.labelKey, { brand: BRAND.name })}
                </PlatformTab>
              ))}
            </PlatformList>
          </PlatformBar>

          {product.platforms.map(platform => (
            <TabPanel key={platform.id} value={platform.id}>
              <PanelLayout>
                <PanelDetails>
                  <PlatformHeader>
                    <PlatformName>{t(platform.labelKey, { brand: BRAND.name })}</PlatformName>
                    <StatusBadge $tone={platform.isIncludedWithOs ? 'accent' : 'neutral'}>
                      {t(platform.badgeKey, { brand: BRAND.name })}
                    </StatusBadge>
                  </PlatformHeader>

                  <PlatformSummary>{t(platform.summaryKey, { brand: BRAND.name })}</PlatformSummary>

                  <RequirementsBox>
                    <RequirementsLabel>{t('product.download.requirementsLabel')}</RequirementsLabel>
                    <RequirementsValue>
                      {t(platform.requirementsKey, { brand: BRAND.name })}
                    </RequirementsValue>
                  </RequirementsBox>

                  <PlatformNote>{t(platform.noteKey, { brand: BRAND.name })}</PlatformNote>
                </PanelDetails>

                <Actions>
                  {platform.isIncludedWithOs ? (
                    <PrimaryInternalLink to={localize('/')}>
                      {t('product.download.cta.exploreOs', { brand: BRAND.name })}
                    </PrimaryInternalLink>
                  ) : (
                    <PrimaryExternalLink href={BRAND.repoUrl} target="_blank" rel="noreferrer">
                      {t('product.download.cta.github')}
                    </PrimaryExternalLink>
                  )}

                  <SecondaryInternalLink to={localize(`/rfds/${product.rfdId}`)}>
                    {t('product.download.cta.rfd', { rfd: product.rfdId })}
                  </SecondaryInternalLink>
                </Actions>
              </PanelLayout>
            </TabPanel>
          ))}
        </TabsRoot>
      </Card>
    </Wrapper>
  )
}
