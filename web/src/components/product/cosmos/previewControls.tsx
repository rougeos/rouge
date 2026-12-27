import type { FC } from 'react'
import { Toggle } from '@base-ui/react/toggle'
import { ToggleGroup } from '@base-ui/react/toggle-group'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import type { Profile } from './previewData'

//
// Constants.
//

const OPTIONS = {
  position: ['left', 'top'],
  address: ['bar', 'palette'],
  profile: ['personal', 'studio'],
} as const

const SYMBOLS = {
  left: 'sidebar', top: 'top', bar: 'lock', palette: 'palette', personal: 'personal', studio: 'work',
} as const

//
// Props.
//

interface PreviewControlsProps {
  readonly position: 'left' | 'top'
  readonly address: 'bar' | 'palette'
  readonly profile: Profile
  readonly onPosition: (position: 'left' | 'top') => void
  readonly onAddress: (address: 'bar' | 'palette') => void
  readonly onProfile: (profile: Profile) => void
}

//
// Style.
//

const Controls = tiwi.div`
  mx-auto
  mt-9
  flex
  w-[92%]
  max-w-[360px]
  flex-col
  justify-center
  gap-2
  lg:w-auto
  lg:max-w-none
  lg:flex-row
  lg:gap-4
`

const Track = tiwi(ToggleGroup)`
  grid
  grid-cols-2
  rounded-full
  bg-white/15
  p-1
  shadow-[inset_0_1px_1px_#ffffff35]
  backdrop-blur-xl
  lg:flex
`

const Option = tiwi(Toggle)`
  flex
  min-h-10
  items-center
  justify-center
  gap-1.5
  rounded-full
  text-xs
  font-medium
  whitespace-nowrap
  text-primary
  transition-colors
  hover:bg-white/10
  data-[pressed]:bg-white
  data-[pressed]:product-on-paper
  data-[pressed]:shadow-md
  lg:px-4
  lg:text-sm
  max-[370px]:[&_svg]:hidden
`

//
// Component.
//

export const PreviewControls: FC<PreviewControlsProps> = props => {
  const { position, address, profile, onPosition, onAddress, onProfile } = props
  const t = useTranslations()
  const values = { position, address, profile }

  return (
    <Controls>
      {(['position', 'address', 'profile'] as const).map(group => (
        <Track
          key={group}
          aria-label={t(`cosmos.${group}`)}
          value={[values[group]]}
          onValueChange={([next]) => {
            if (next === 'left' || next === 'top') {
              onPosition(next)
            } else if (next === 'bar' || next === 'palette') {
              onAddress(next)
            } else if (next === 'personal' || next === 'studio') {
              onProfile(next)
            }
          }}
        >
          {OPTIONS[group].map(option => (
            <Option key={option} value={option}>
              <ProductGlyph name={SYMBOLS[option]} size={16} />
              {t(`cosmos.${option}`)}
            </Option>
          ))}
        </Track>
      ))}
    </Controls>
  )
}
