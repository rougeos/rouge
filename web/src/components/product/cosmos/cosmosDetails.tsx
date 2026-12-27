import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../../../brand'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import { CosmosSection } from './cosmosSection'

//
// Constants.
//

const FEATURES = ['speed', 'extensions', 'keyboard', 'cloud', 'compass', 'source'] as const

//
// Style.
//

const Grid = tiwi.ul`
  grid
  gap-x-[6%]
  gap-y-9
  sm:grid-cols-2
  lg:grid-cols-3
  lg:gap-y-14
`

const Tile = tiwi.div`
  grid
  size-14
  place-items-center
  rounded-[32%]
  bg-linear-to-br
  product-on-photo
  text-primary
  shadow-[inset_0_2px_3px_#fffa,inset_0_-3px_4px_#0002,0_4px_10px_#10153118]
  [&_svg]:drop-shadow-[0_1px_1px_#0002]
  ${{
    symbol: {
      speed: `from-[#ffca5c] via-[#ff832a] to-[#e63317]`,
      extensions: `from-[#97e9ff] via-[#1b7cff] to-[#1a24bf]`,
      keyboard: `from-[#afbdce] via-[#545e79] to-[#13182a]`,
      cloud: `from-[#92fff8] via-[#17a0ec] to-[#214af7]`,
      compass: `from-[#95f5ac] via-[#14b584] to-[#036e71]`,
      source: `from-[#eabaff] via-[#9665ff] to-[#4724bd]`,
    },
  }}
`

const Heading = tiwi.h3`
  mt-5
  text-[21px]
  leading-tight
  font-semibold
  tracking-[-0.03em]
`

const Text = tiwi.p`
  mt-2
  text-[17px]
  leading-[1.45]
  tracking-[-0.012em]
  text-pretty
  text-secondary
`

//
// Component.
//

export const CosmosDetails: FC = () => {
  const t = useTranslations()
  return (
    <CosmosSection id="details" title={t('cosmos.fastTitle')} introduction={t('cosmos.fastIntro')} isTinted>
      <Grid>
        {FEATURES.map(feature => (
          <li key={feature}>
            <Tile $symbol={feature}>
              <ProductGlyph name={feature === 'source' ? 'code' : feature} size={31} />
            </Tile>
            <Heading>{t(`cosmos.${feature}`)}</Heading>
            <Text>{t(`cosmos.${feature}Text`, {
              brand: BRAND.name,
              product: BRAND.cosmos,
              license: BRAND.license,
            })}</Text>
          </li>
        ))}
      </Grid>
    </CosmosSection>
  )
}
