import type { FC } from 'react'
import { Tabs } from '@base-ui/react/tabs'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../../brand'
import { useLocale } from '../../../i18n'
import { ProductShot } from '../../productShot'
import { ProductGlyph } from '../productGlyph'

//
// Constants.
//

const PLATFORMS = ['os', 'mac', 'windows'] as const

//
// Style.
//

const Band = tiwi.section`
  product-width
  py-16
  text-center
  sm:py-24
`

const Mark = tiwi.img`
  mx-auto
  mb-6
  size-24
  drop-shadow-[0_10px_14px_#2234eb3b]
`

const Title = tiwi.h2`
  product-display
`

const Status = tiwi.p`
  mt-5
  text-lg
  leading-snug
  text-balance
  text-secondary-solid
`

const Platforms = tiwi(Tabs.Root)`
  mt-8
`

const Options = tiwi(Tabs.List)`
  inline-flex
  max-w-full
  rounded-full
  bg-fill-2
  p-1
`

const Option = tiwi(Tabs.Tab)`
  min-h-11
  rounded-full
  px-3
  text-sm
  font-medium
  data-[active]:bg-surface-1
  data-[active]:shadow-sm
  sm:px-6
  sm:text-base
`

const Note = tiwi(Tabs.Panel)`
  mx-auto
  mt-5
  min-h-16
  max-w-lg
  leading-snug
  text-balance
  text-secondary-solid
`

const Source = tiwi.a`
  product-action
  min-h-12
  px-5
`

const Decision = tiwi(Link)`
  mx-auto
  mt-5
  block
  w-fit
  text-sm
  font-medium
  text-accent-ink
  underline-offset-4
  hover:underline
`

const Family = tiwi.section`
  product-width
  product-stage
  mb-6
  grid
  items-center
  gap-8
  bg-[linear-gradient(125deg,#050723_10%,#1f3188_68%,#636dff)]
  px-[6%]
  pt-10
  text-white
  md:min-h-[360px]
  md:grid-cols-2
  md:py-12
`

const FamilyTitle = tiwi.h2`
  text-[clamp(32px,4.2cqw,52px)]
  font-semibold
  leading-[1.06]
  tracking-[-0.04em]
`

const Line = tiwi.span`
  mt-2
  block
  text-balance
  text-[#c2ccff]
`

const Links = tiwi.div`
  mt-6
  flex
  flex-wrap
  gap-x-6
  gap-y-2
  text-sm
  font-medium
  sm:text-base
`

const FamilyLink = tiwi(Link)`
  inline-flex
  min-h-11
  items-center
  gap-1
  underline-offset-4
  hover:underline
`

const Desktop = tiwi.div`
  relative
  -mb-10
  rounded-xl
  shadow-floating
  md:absolute
  md:top-[14%]
  md:start-[56%]
  md:w-[62%]
`

//
// Component.
//

export const CosmosDownload: FC = () => {
  const { t, localize } = useLocale()

  return (
    <>
      <Band id="download">
        <Mark src="/cosmos/orbit.svg" alt="" />
        <Title>{t('cosmos.download', { product: BRAND.cosmos })}</Title>
        <Status>{t('cosmos.status', { product: BRAND.cosmos })}</Status>
        <Platforms defaultValue="os">
          <Options aria-label={t('product.platform')}>
            {PLATFORMS.map(id => (
              <Option key={id} value={id}>{t(`product.${id}`, { brand: BRAND.name })}</Option>
            ))}
          </Options>
          {PLATFORMS.map(id => (
            <Note key={id} value={id}>{t(`cosmos.${id}.note`, { brand: BRAND.name })}</Note>
          ))}
        </Platforms>
        <Source href={BRAND.repoUrl}>
          {t('product.source')}
          <ProductGlyph name="upRight" size={16} />
        </Source>
        <Decision to={localize('/rfds/D69')}>{t('cosmos.decision')}</Decision>
      </Band>
      <Family>
        <div>
          <FamilyTitle>
            {t('cosmos.family', { brand: BRAND.name })}
            <Line>{t('cosmos.home')}</Line>
          </FamilyTitle>
          <Links>
            <FamilyLink to={localize('/')}>
              {t('product.family', { brand: BRAND.name })}
              <ProductGlyph name="next" size={14} />
            </FamilyLink>
            <FamilyLink to={localize('/guide')}>
              {t('nav.guide')}
              <ProductGlyph name="next" size={14} />
            </FamilyLink>
          </Links>
        </div>
        <Desktop>
          <ProductShot shotId="files" alt="" isFramed={false} />
        </Desktop>
      </Family>
    </>
  )
}
