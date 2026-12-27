import type { FC } from 'react'
import { Slider } from '@base-ui/react/slider'
import tiwi from 'tiwi'

//
// Props.
//

interface RewindTrackProps {
  readonly label: string
  readonly stops: readonly string[]
  readonly descriptions?: readonly string[]
  readonly index: number
  readonly isYear?: boolean
  readonly onIndexChange: (index: number) => void
}

//
// Style.
//

const Root = tiwi(Slider.Root)`
  av-slider
`

const Control = tiwi(Slider.Control)`
  av-track-control
`

const Track = tiwi(Slider.Track)`
  av-track
`

const Tick = tiwi.span`
  av-tick
`

const Thumb = tiwi(Slider.Thumb)`
  av-thumb
`

//
// Component.
//

export const RewindTrack: FC<RewindTrackProps> = props => {
  const { label, stops, descriptions, index, isYear, onIndexChange } = props

  return (
    <Root value={index} min={0} max={stops.length - 1} step={1} data-year={isYear}
      onValueChange={value => onIndexChange(Number(value))}
    >
      <Control>
        <Track>
          {stops.map((stop, i) => (
            <Tick key={stop} aria-hidden="true" data-current={i === index}>
              <span>{stop}</span>
            </Tick>
          ))}
          <Thumb aria-label={label} aria-valuetext={descriptions?.[index] ?? stops[index]} />
        </Track>
      </Control>
    </Root>
  )
}
