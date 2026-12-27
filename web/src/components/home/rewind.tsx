import { useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { LakeFiles } from './lakeFiles'
import { PhotoPeek } from './photoPeek'
import { Replay } from '../scene/replay'

//
// Constants.
//

const STOPS = ['six', 'quarter', 'half', 'past', 'now'] as const

//
// Style.
//

const Panel = tiwi.div`
  hv-timeline
`

const Time = tiwi.strong`
  hv-time
`

const Track = tiwi.div`
  hv-track
`

const Scrubber = tiwi.input`
  hv-scrubber
`

const Labels = tiwi.div`
  hv-labels
`

const Restore = tiwi(Button)`
  hv-button
  hv-default
`

//
// Component.
//

export const Rewind: FC = () => {
  const t = useTranslations()
  const [hasRestored, setHasRestored] = useState(false)
  const [position, setPosition] = useState(3)
  const isNow = position === 4
  const time = isNow ? t('home.lake.now') : t('home.lake.today', { time: t(`home.lake.${STOPS[position]}`) })
  const isMissing = isNow && !hasRestored

  return (
    <>
      <LakeFiles count={isNow ? 96 : 0} isArchived={isMissing} isSelected={!isMissing} />
      <PhotoPeek status={isMissing ? 'missing' : isNow ? 'restored' : 'past'} />
      <Panel>
        <Time aria-live="polite">{time}</Time>
        <Track>
          <Scrubber
            type="range"
            min={0}
            max={4}
            step={1}
            value={position}
            aria-label={t('home.lake.time')}
            aria-valuetext={time}
            onChange={event => setPosition(event.currentTarget.valueAsNumber)}
          />
          <Labels aria-hidden="true">
            {STOPS.map(stop => <span key={stop}>{t(`home.lake.${stop}`)}</span>)}
          </Labels>
        </Track>
        {hasRestored ? (
          <Replay
            onReplay={() => {
              setHasRestored(false)
              setPosition(3)
            }}
          />
        ) : (
          <Restore
            type="button"
            disabled={isNow}
            onClick={() => {
              setHasRestored(true)
              setPosition(4)
            }}
          >
            {t('home.agents.bringBack')}
          </Restore>
        )}
      </Panel>
    </>
  )
}
