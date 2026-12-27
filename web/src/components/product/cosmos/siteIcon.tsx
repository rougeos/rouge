import type { FC } from 'react'
import tiwi from 'tiwi'
import { ProductGlyph } from '../productGlyph'
import type { Site } from './previewData'

//
// Constants.
//

const ICONS = {
  journal: 'mountain',
  train: 'train',
  map: 'map',
  mail: 'mail',
  prism: 'prism',
  code: 'code',
  type: 'type',
  color: 'swatch',
} as const

//
// Props.
//

interface SiteIconProps {
  readonly site: Site
  readonly size?: number
}

//
// Style.
//

const Tile = tiwi.span`
  grid
  shrink-0
  place-items-center
  rounded-[28%]
  product-on-photo
  text-primary
  shadow-[inset_0_1px_1px_#ffffff42,0_1px_2px_#0001]

  ${{
    icon: {
      journal: `bg-linear-to-br from-[#ff9045] to-[#e73620]`,
      train: `bg-[#d82b45]`,
      mail: `bg-linear-to-b from-[#55baff] to-[#1163ea]`,
      map: `bg-linear-to-br from-[#2cdc89] to-[#007f77]`,
      prism: `bg-linear-to-br from-[#ae80ff] to-[#4929e9]`,
      code: `bg-[#202137]`,
      type: `bg-[#8b4132]`,
      color: `bg-linear-to-br from-[#f65770] to-[#a825de]`,
    },
  }}
`

//
// Component.
//

export const SiteIcon: FC<SiteIconProps> = props => {
  const { site, size = 18 } = props

  return (
    <Tile $icon={site} style={{ width: size, height: size }}>
      <ProductGlyph name={ICONS[site]} size={Math.round(size * 0.78)} />
    </Tile>
  )
}
