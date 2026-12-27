import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import type { ShotId } from '../../shots/manifest'
import { ProductShot } from '../productShot'

//
// Props.
//

interface DesktopWindowProps {
  readonly shot: ShotId
  readonly isPriority?: boolean
}

//
// Style.
//

// The canvas includes a 24pt shadow margin. Frame the window itself on the wallpaper.
const Frame = tiwi.div`
  audience-window
  overflow-hidden
  shadow-window
  ${{
    files: `audience-window-files`,
  }}
`

const Crop = tiwi.div`
  audience-crop
`

//
// Component.
//

export const DesktopWindow: FC<DesktopWindowProps> = props => {
  const { shot, isPriority } = props
  const t = useTranslations()

  return (
    <Frame $files={shot === 'files'}>
      <Crop>
        <ProductShot
          shotId={shot}
          alt={t(shot === 'files' ? 'audience.files.alt' : 'audience.preview.alt')}
          isPriority={isPriority}
          isFramed={false}
        />
      </Crop>
    </Frame>
  )
}
