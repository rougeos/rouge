import type { FC } from 'react'
import { Tabs } from '@base-ui/react/tabs'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../../brand'
import { useLocale } from '../../../i18n'
import { PRODUCTS } from '../../../products'
import { ProductShot } from '../../productShot'
import { ProductGlyph } from '../productGlyph'

//
// Constants.
//

const PLATFORMS = ['os', 'mac', 'windows'] as const

//
// Style.
//

const Download = tiwi.section`
  product-width
  pt-[clamp(3.5rem,5vw,5rem)]
  text-center
`

const Icon = tiwi.img`
  mx-auto
  mb-4
  size-16
  drop-shadow-[0_6px_12px_#3042ed30]
`

const Heading = tiwi.h2`
  product-display
`

const Platforms = tiwi(Tabs.Root)`
  mt-7
`

const Options = tiwi(Tabs.List)`
  mx-auto
  flex
  w-fit
  max-w-full
  rounded-full
  bg-fill-2
  p-1
`

const Platform = tiwi(Tabs.Tab)`
  min-h-10
  rounded-full
  px-3
  text-sm
  font-medium
  text-secondary
  hover:text-primary
  data-[active]:bg-material-segment
  data-[active]:text-primary
  data-[active]:shadow-sm
  sm:px-6
  sm:text-base
  max-[365px]:px-2
  max-[365px]:text-xs
`

const Description = tiwi(Tabs.Panel)`
  mt-5
  text-[17px]
  font-medium
  text-balance
`

const Status = tiwi.p`
  mt-1
  text-base
  leading-snug
  text-balance
  text-secondary
`

const Links = tiwi.div`
  mt-6
  flex
  flex-wrap
  items-center
  justify-center
  gap-x-6
  gap-y-2
  text-sm
  font-medium
  [&_a:hover]:underline
  [&_a]:underline-offset-4
`

const Follow = tiwi.a`
  product-action
  min-h-11
  px-5
`

const Design = tiwi(Link)`
  inline-flex
  min-h-11
  items-center
  gap-1
`

const Banner = tiwi.div`
  product-stage
  cosmos-night
  mt-[clamp(3rem,5vw,5rem)]
  grid
  items-center
  gap-8
  text-start
  md:grid-cols-[43%_1fr]
`

const Story = tiwi.div`
  px-7
  pt-9
  product-on-photo
  text-primary
  md:py-[5cqw]
  md:ps-[5cqw]
  md:pe-0
`

const Family = tiwi.h3`
  text-[clamp(32px,4.3cqw,52px)]
  font-semibold
  leading-[1.04]
  tracking-[-0.045em]
  text-balance
`

const Introduction = tiwi.p`
  mt-4
  text-[clamp(16px,1.65cqw,20px)]
  leading-snug
  tracking-[-0.018em]
  text-pretty
`

const Discover = tiwi.div`
  mt-5
  flex
  flex-wrap
  gap-x-5
  gap-y-2
  text-sm
  font-semibold
  underline-offset-4
  [&_a]:inline-flex
  [&_a]:min-h-9
  [&_a]:items-center
  [&_a]:gap-1
  [&_a:hover]:underline
`

const Desktop = tiwi.div`
  ms-[6%]
  -mb-[8%]
  w-[100%]
  drop-shadow-[0_10px_32px_#05073999]
  md:mt-[4cqw]
  md:ms-0
  md:-me-[15%]
  md:w-[115%]
  md:self-end
`

//
// Component.
//

export const CosmosDownload: FC = () => {
  const { t, localize } = useLocale()
  const brand = BRAND.name
  const product = BRAND.cosmos

  return (
    <Download id="download">
      <Icon src={PRODUCTS.cosmos.icon} alt="" />
      <Heading>{t('product.get', { product })}</Heading>
      <Platforms defaultValue="os">
        <Options aria-label={t('product.platform')}>
          {PLATFORMS.map(platform => (
            <Platform key={platform} value={platform}>
              {t(`product.${platform}`, { brand })}
            </Platform>
          ))}
        </Options>
        {PLATFORMS.map(platform => (
          <Description key={platform} value={platform}>
            {t(platform === 'os' ? 'cosmos.included' : 'cosmos.standalone', { brand })}
          </Description>
        ))}
      </Platforms>
      <Status>{t('cosmos.status')}</Status>
      <Links>
        <Follow href={BRAND.repoUrl}>
          {t('product.follow')}
          <ProductGlyph name="upRight" size={14} />
        </Follow>
        <Design to={localize('/rfds/D555')}>
          {t('cosmos.decision')}
          <ProductGlyph name="next" size={14} />
        </Design>
      </Links>
      <Banner>
        <Story>
          <Family>{t('product.family', { brand })}</Family>
          <Introduction>{t('cosmos.familyText', { brand, product })}</Introduction>
          <Discover>
            <Link to={localize('/')}>{t('product.home', { brand })}<ProductGlyph name="next" size={14} /></Link>
            <Link to={localize('/guide')}>{t('nav.guide')}</Link>
            <Link to={localize('/rfds')}>{t('nav.rfds')}</Link>
          </Discover>
        </Story>
        <Desktop>
          <ProductShot shotId="files" alt={t('product.files', { brand })} isFramed={false} />
        </Desktop>
      </Banner>
    </Download>
  )
}
