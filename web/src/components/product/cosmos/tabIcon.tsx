import type { FC } from 'react'
import tiwi from 'tiwi'
import { ProductGlyph } from '../productGlyph'
import type { PageId } from './previewPage'

//
// Props.
//

interface TabIconProps {
  readonly page: PageId
}

//
// Style.
//

const Tile = tiwi.span`
  grid
  size-[1.42em]
  shrink-0
  place-items-center
  rounded-[0.38em]
  text-white
  shadow-xs
  [&_svg]:size-[74%]
  ${{
    page: {
      mountain: `bg-[#ed643e]`,
      notes: `bg-[#e4991a]`,
      prism: `bg-[#7350e8]`,
      code: `bg-[#168575]`,
    },
  }}
`

//
// Component.
//

export const TabIcon: FC<TabIconProps> = props => {
  const { page } = props
  return (
    <Tile $page={page}>
      <ProductGlyph name={page} />
    </Tile>
  )
}
