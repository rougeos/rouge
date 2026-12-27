import { useState, type FC } from 'react'
import tiwi from 'tiwi'
import { useLocale } from '../../../i18n'
import { CaretText } from '../../scene/caretText'
import { Replay } from '../../scene/replay'
import { RewindTrack } from '../rewindTrack'
import { SceneButton } from '../sceneButton'
import { useSceneFocus } from '../useSceneFocus'

//
// Style.
//

const Stage = tiwi.div`
  av-stage
  av-toast
`

const Sheet = tiwi.div`
  av-document
`

const Panel = tiwi.div`
  av-timeline
`

const Change = tiwi.p`
  av-change
`

//
// Component.
//

export const ToastRewind: FC = () => {
  const { t, locale } = useLocale()
  const [index, setIndex] = useState(0)
  const [restored, setRestored] = useState<number>()
  const scene = useSceneFocus()
  const clock = new Intl.DateTimeFormat(locale, { hour: 'numeric', minute: '2-digit', timeZone: 'UTC' })
  const stops = Array.from({ length: 16 }, (_, i) => clock.format(Date.UTC(2026, 5, 12, 14, 15 + i * 15)))
  const version = (i: number) => t(i < 8 ? 'apple.canoe' : 'apple.lifetime')

  return (
    <Stage ref={scene}>
      <Sheet>
        <time>{stops[index]}</time>
        <div>
          <p>{t('apple.opening')}</p>
          <Change key={version(index)}>{version(index)}</Change>
        </div>
      </Sheet>
      <Sheet aria-live="polite">
        <time>{stops[15]}</time>
        <div>
          <p>{t('apple.opening')}</p>
          <Change key={restored ?? 15}>
            {restored === undefined ? version(15) : <CaretText text={version(restored)} />}
          </Change>
        </div>
      </Sheet>
      <Panel>
        <RewindTrack label={t('apple-fans.three.label')} stops={stops} index={index} onIndexChange={setIndex} />
        {restored === undefined ? (
          <SceneButton isDefault isDisabled={index === 15} onClick={() => setRestored(index)}>
            {t('apple.restore', { time: stops[index] })}
          </SceneButton>
        ) : (
          <Replay onReplay={() => {
            setRestored(undefined)
            setIndex(0)
          }} />
        )}
      </Panel>
    </Stage>
  )
}
