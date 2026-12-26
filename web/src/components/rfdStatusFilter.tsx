import type { FC } from 'react'
import { Toggle } from '@base-ui/react/toggle'
import { ToggleGroup } from '@base-ui/react/toggle-group'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import type { MessageKey } from '../i18n'
import { isValidRfdStatusFilter } from '../lib/rfds'
import type { RfdStatusCounts, RfdStatusFilterValue } from '../lib/rfds'

//
// Constants.
//

const OPTION_KEYS: Record<RfdStatusFilterValue, MessageKey> = {
  all: 'rfds.status.all',
  decided: 'rfds.status.decided',
  refined: 'rfds.status.refined',
  superseded: 'rfds.status.superseded',
  reversed: 'rfds.status.reversed',
}

//
// Props.
//

interface RfdStatusFilterProps {
  readonly value: RfdStatusFilterValue
  readonly counts: RfdStatusCounts
  readonly onChange: (nextStatus: RfdStatusFilterValue) => void
}

//
// Style.
//

const Track = tiwi(ToggleGroup)`
  inline-flex
  min-h-11
  flex-wrap
  items-center
  gap-0.5
  rounded-lg
  border
  border-line-0
  bg-fill-1
  p-0.5
`

const Segment = tiwi(Toggle)`
  inline-flex
  min-h-9
  grow
  justify-center
  items-center
  gap-1.5
  rounded-md
  px-2
  lg:px-3
  py-1
  text-xs
  font-medium
  text-secondary
  transition-colors
  hover:text-primary

  data-[pressed]:bg-material-segment
  data-[pressed]:text-primary
  data-[pressed]:shadow-xs

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const Count = tiwi.span`
  font-mono
  text-code-xs
  tabular-nums
  text-secondary-solid
`

//
// Component.
//

function getCountForOption(option: RfdStatusFilterValue, counts: RfdStatusCounts): number {
  if (option === 'all') {
    return counts.total
  }
  return counts[option]
}

export const RfdStatusFilter: FC<RfdStatusFilterProps> = props => {
  const { value, counts, onChange } = props
  const t = useTranslations()

  const options: readonly RfdStatusFilterValue[] = (
    ['all', 'decided', 'refined', 'superseded', 'reversed'] as const
  ).filter(option => option === 'all' || option === value || getCountForOption(option, counts) > 0)

  const handleValueChange = (nextValues: readonly string[]): void => {
    const selected = nextValues[0]
    if (selected !== undefined && isValidRfdStatusFilter(selected)) {
      onChange(selected)
    }
  }

  return (
    <Track
      aria-label={t('rfds.filter.statusGroup')}
      value={[value]}
      onValueChange={handleValueChange}
    >
      {options.map(option => (
        <Segment key={option} value={option}>
          <span>{t(OPTION_KEYS[option])}</span>
          <Count>{getCountForOption(option, counts)}</Count>
        </Segment>
      ))}
    </Track>
  )
}
