import type { FC } from 'react'
import tiwi from 'tiwi'
import { ProductShot } from '../productShot'

//
// Props.
//

interface RidgePhotoProps {
  readonly alt: string
}

//
// Style.
//

// Preview's canvas puts the 896 × 540 picture at (32, 68). Frame the
// photograph from that same localized render wherever the story needs it.
const Picture = tiwi.div`
  aspect-[896/540]
  overflow-hidden
  rounded-lg
  [&_figure]:-mx-[3.6%]
  [&_figure]:-mt-[7.65%]
`

//
// Component.
//

export const RidgePhoto: FC<RidgePhotoProps> = props => {
  const { alt } = props
  return (
    <Picture>
      <ProductShot shotId="preview" alt={alt} isFramed={false} />
    </Picture>
  )
}
