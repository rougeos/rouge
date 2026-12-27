import type { FC } from 'react'
import { RadioGroup } from '@base-ui/react/radio-group'
import { Radio } from '@base-ui/react/radio'
import tiwi from 'tiwi'

//
// Props.
//

interface TimeSwitchProps {
  readonly label: string
  readonly times: readonly string[]
  readonly index: number
  readonly onIndexChange: (index: number) => void
}

//
// Style.
//

const Group = tiwi(RadioGroup)`
  av-times
`

const Choice = tiwi(Radio.Root)`
  av-time
`

//
// Component.
//

export const TimeSwitch: FC<TimeSwitchProps> = props => {
  const { label, times, index, onIndexChange } = props
  return (
    <Group aria-label={label} value={index} onValueChange={value => onIndexChange(Number(value))}>
      {times.map((time, i) => <Choice key={time} value={i}>{time}</Choice>)}
    </Group>
  )
}
