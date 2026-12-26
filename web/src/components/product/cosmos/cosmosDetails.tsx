import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../../../brand'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'

//
// Constants.
//

const DETAILS = [
  ['extensions', 'extensions'],
  ['switch', 'sidebar'],
  ['privacy', 'lock'],
  ['keyboard', 'keyboard'],
  ['profile', 'profile'],
  ['source', 'code'],
] as const

//
// Style.
//

const Band = tiwi.section`
  bg-(--gallery)
  py-16
  sm:py-24
  lg:py-28
`

const Inner = tiwi.div`
  product-width
`

const Title = tiwi.h2`
  product-display
`

const Grid = tiwi.ul`
  mt-10
  grid
  gap-10
  sm:mt-16
  sm:grid-cols-2
  lg:grid-cols-3
  lg:gap-x-14
  lg:gap-y-16
`

const Icon = tiwi.div`
  mb-4
  grid
  size-12
  place-items-center
  rounded-[29%]
  bg-linear-to-b
  text-white
  shadow-[inset_0_1px_2px_#ffffff77,inset_0_-2px_3px_#0000001a,0_3px_6px_#12173818]
  ${{
    kind: {
      extensions: `from-[#52dfad] to-[#02935e]`,
      switch: `from-[#54bbff] to-[#1341ec]`,
      privacy: `from-[#cf90ff] to-[#7136dc]`,
      keyboard: `from-[#58617b] to-[#1b2137]`,
      profile: `from-[#ffad58] to-[#f04133]`,
      source: `from-[#29d4ee] to-[#00649e]`,
    },
  }}
`

const Detail = tiwi.p`
  text-[17px]
  leading-[1.45]
  tracking-[-0.015em]
  text-secondary
`

const Lead = tiwi.strong`
  font-semibold
  text-primary
`

//
// Component.
//

export const CosmosDetails: FC = () => {
  const t = useTranslations()

  return (
    <Band>
      <Inner>
        <Title>{t('cosmos.more')}</Title>
        <Grid>
          {DETAILS.map(([kind, glyph]) => (
            <li key={kind}>
              <Icon $kind={kind}><ProductGlyph name={glyph} size={28} /></Icon>
              <Detail>
                <Lead>{t(`cosmos.${kind}.title`)}</Lead>{' '}
                {t(`cosmos.${kind}.body`, { license: BRAND.license })}
              </Detail>
            </li>
          ))}
        </Grid>
      </Inner>
    </Band>
  )
}
