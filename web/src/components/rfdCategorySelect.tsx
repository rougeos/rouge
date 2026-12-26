import type { FC } from 'react'
import { Select } from '@base-ui/react/select'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'

//
// Constants.
//

const ALL_VALUE = '__all__'

//
// Props.
//

interface RfdCategorySelectProps {
  readonly value: string
  readonly categories: readonly string[]
  readonly categoryCounts: ReadonlyMap<string, number>
  readonly totalCount: number
  readonly onChange: (nextCategory: string) => void
}

//
// Style.
//

const Trigger = tiwi(Select.Trigger)`
  inline-flex
  min-h-11
  w-full
  items-center
  justify-between
  gap-2
  rounded-lg
  border
  border-line-1
  bg-surface-1
  px-3
  py-2
  text-xs
  font-medium
  text-primary
  transition-colors
  hover:border-line-2
  hover:bg-fill-1
  min-w-0

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const TriggerText = tiwi.span`
  truncate
`

const TriggerIcon = tiwi(Select.Icon)`
  inline-flex
  shrink-0
  items-center
  text-secondary-solid
`

const ChevronSvg = tiwi.svg`
  h-3.5
  w-3.5
`

const Positioner = tiwi(Select.Positioner)`
  z-overlay
  outline-none
`

const Popup = tiwi(Select.Popup)`
  min-w-56
  max-h-[min(24rem,var(--available-height))]
  max-w-[calc(100vw-2rem)]
  overflow-y-auto
  rounded-xl
  border
  border-line-1
  bg-surface-1
  p-1
  shadow-menu
  outline-none
`

const Item = tiwi(Select.Item)`
  flex
  min-h-9
  cursor-default
  items-center
  justify-between
  gap-3
  rounded-lg
  px-2.5
  py-2
  text-xs
  text-primary
  outline-none
  select-none

  data-[highlighted]:bg-fill-2
  data-[selected]:font-medium
`

const ItemLead = tiwi.span`
  flex
  min-w-0
  items-center
  gap-2
`

const IndicatorSlot = tiwi.span`
  inline-flex
  h-3.5
  w-3.5
  shrink-0
  items-center
  justify-center
  text-accent-hover
`

const CheckSvg = tiwi.svg`
  h-3.5
  w-3.5
`

const ItemLabel = tiwi(Select.ItemText)`
  truncate
`

const ItemCount = tiwi.span`
  shrink-0
  font-mono
  text-code-xs
  tabular-nums
  text-secondary-solid
`

//
// Component.
//

export const RfdCategorySelect: FC<RfdCategorySelectProps> = props => {
  const { value, categories, categoryCounts, totalCount, onChange } = props
  const t = useTranslations()

  const selectedValue = value.length > 0 ? value : ALL_VALUE
  const selectedLabel = value.length > 0 ? value : t('rfds.filter.allCategories')

  const handleValueChange = (next: string | null): void => {
    if (next === null || next === ALL_VALUE) {
      onChange('')
      return
    }
    onChange(next)
  }

  return (
    <Select.Root value={selectedValue} onValueChange={handleValueChange}>
      <Trigger aria-label={t('rfds.filter.categoryLabel')}>
        <TriggerText>{selectedLabel}</TriggerText>
        <TriggerIcon>
          <ChevronSvg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth={2}
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
          >
            <polyline points="6 9 12 15 18 9" />
          </ChevronSvg>
        </TriggerIcon>
      </Trigger>

      <Select.Portal>
        <Positioner sideOffset={6} align="end" alignItemWithTrigger={false}>
          <Popup>
            <Select.List>
              <Item value={ALL_VALUE}>
                <ItemLead>
                  <IndicatorSlot>
                    <Select.ItemIndicator>
                      <CheckSvg
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth={2.25}
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        aria-hidden="true"
                      >
                        <polyline points="20 6 9 17 4 12" />
                      </CheckSvg>
                    </Select.ItemIndicator>
                  </IndicatorSlot>
                  <ItemLabel>{t('rfds.filter.allCategories')}</ItemLabel>
                </ItemLead>
                <ItemCount>{totalCount}</ItemCount>
              </Item>

              {categories.map(category => (
                <Item key={category} value={category}>
                  <ItemLead>
                    <IndicatorSlot>
                      <Select.ItemIndicator>
                        <CheckSvg
                          viewBox="0 0 24 24"
                          fill="none"
                          stroke="currentColor"
                          strokeWidth={2.25}
                          strokeLinecap="round"
                          strokeLinejoin="round"
                          aria-hidden="true"
                        >
                          <polyline points="20 6 9 17 4 12" />
                        </CheckSvg>
                      </Select.ItemIndicator>
                    </IndicatorSlot>
                    <ItemLabel>{category}</ItemLabel>
                  </ItemLead>
                  <ItemCount>{categoryCounts.get(category) ?? 0}</ItemCount>
                </Item>
              ))}
            </Select.List>
          </Popup>
        </Positioner>
      </Select.Portal>
    </Select.Root>
  )
}
