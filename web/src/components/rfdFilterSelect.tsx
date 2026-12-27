import type { FC } from 'react'
import { Select } from '@base-ui/react/select'
import tiwi from 'tiwi'

//
// Props.
//

interface RfdFilterSelectProps {
  readonly label: string
  readonly value: string
  readonly options: readonly {
    readonly value: string
    readonly label: string
  }[]
  readonly onChange: (value: string) => void
}

//
// Style.
//

const Trigger = tiwi(Select.Trigger)`
  site-focus
  inline-flex
  min-h-11
  min-w-0
  items-center
  gap-1
  text-xs
  font-medium
  text-secondary
  hover:text-primary
  data-popup-open:text-primary
  sm:gap-1.5
  md:min-h-9
`

const Value = tiwi.span`
  truncate
`

const Chevron = tiwi.svg`
  size-3
  shrink-0
`

const Positioner = tiwi(Select.Positioner)`
  z-50
  outline-none
`

const Popup = tiwi(Select.Popup)`
  max-h-[min(24rem,var(--available-height))]
  min-w-40
  overflow-y-auto
  rounded-lg
  border
  border-line-1
  bg-surface-1
  p-1
  shadow-menu
  outline-none
`

const Choice = tiwi(Select.Item)`
  flex
  min-h-10
  items-center
  justify-between
  gap-3
  rounded
  px-3
  text-sm
  text-primary
  outline-none
  select-none
  data-highlighted:bg-fill-2
  data-selected:font-semibold
  md:min-h-9
`

const Check = tiwi.svg`
  size-3.5
  stroke-accent
`

//
// Component.
//

export const RfdFilterSelect: FC<RfdFilterSelectProps> = props => {
  const { label, value, options, onChange } = props
  const selected = options.find(option => option.value === value)

  return (
    <Select.Root
      value={value}
      items={options}
      onValueChange={next => {
        if (next !== null) {
          onChange(next)
        }
      }}
    >
      <Trigger aria-label={label}>
        <Value>{selected === options[0] ? label : selected?.label}</Value>
        <Chevron viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
          <path d="m2 4 4 4 4-4" />
        </Chevron>
      </Trigger>
      <Select.Portal>
        <Positioner sideOffset={4} align="end" alignItemWithTrigger={false}>
          <Popup>
            <Select.List>
              {options.map(option => (
                <Choice key={option.value} value={option.value}>
                  <Select.ItemText>{option.label}</Select.ItemText>
                  <Select.ItemIndicator>
                    <Check viewBox="0 0 16 16" fill="none" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
                      <path d="m2 8 4 4 8-8" />
                    </Check>
                  </Select.ItemIndicator>
                </Choice>
              ))}
            </Select.List>
          </Popup>
        </Positioner>
      </Select.Portal>
    </Select.Root>
  )
}
