import type { FC } from 'react'
import { Toggle } from '@base-ui/react/toggle'
import { ToggleGroup } from '@base-ui/react/toggle-group'
import tiwi from 'tiwi'
import type { MessageKey } from '../../i18n'
import { useTranslations } from '../../i18n'
import { AudienceIcon } from './audienceIcon'
import type { AudienceIconProps } from './audienceIcon'

//
// Props.
//

interface AudiencePickerProps {
  readonly label: MessageKey
  readonly options: readonly {
    readonly label: MessageKey
    readonly icon?: AudienceIconProps['name']
  }[]
  readonly index: number
  readonly isCompact?: boolean
  readonly onSelect: (index: number) => void
}

//
// Style.
//

const Track = tiwi(ToggleGroup)`
  inline-grid
  max-w-full
  grid-cols-2
  rounded-[26px]
  bg-fill-2
  p-1
  sm:grid-flow-col
  sm:grid-cols-none
  ${{
    compact: `
      min-[370px]:grid-flow-col
      min-[370px]:grid-cols-none
    `,
  }}
`

const Option = tiwi(Toggle)`
  flex
  min-h-11
  items-center
  justify-center
  gap-2
  rounded-full
  px-3
  text-sm
  font-semibold
  text-primary
  hover:bg-fill-1
  data-[pressed]:bg-surface-1
  data-[pressed]:shadow-md
  focus-visible:outline-2
  focus-visible:outline-current
  xl:px-5
  ${{
    compact: `
      px-2
      font-mono
      text-code-xs
      md:px-1.5
      lg:px-3
      lg:text-code-sm
      xl:px-3
    `,
  }}
`

const SelectionMark = tiwi.span`
  invisible
  hidden
  size-2
  lg:block
  rounded-full
  bg-accent
  ${{
    active: `visible`,
  }}
`

//
// Component.
//

export const AudiencePicker: FC<AudiencePickerProps> = props => {
  const { label, options, index, isCompact, onSelect } = props
  const t = useTranslations()

  return (
    <Track
      $compact={isCompact}
      aria-label={t(label)}
      value={[String(index)]}
      onValueChange={values => {
        if (values.length) {
          onSelect(Number(values[0]))
        }
      }}
    >
      {options.map((option, position) => (
        <Option key={option.label} value={String(position)} $compact={isCompact}>
          {option.icon ? (
            <AudienceIcon name={option.icon} size={17} />
          ) : (
            <SelectionMark $active={index === position} />
          )}
          {t(option.label)}
        </Option>
      ))}
    </Track>
  )
}
