import { useState, type FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { Replay } from '../../scene/replay'
import { inlineCode } from '../chapter'
import { RewindTrack } from '../rewindTrack'
import { SceneButton } from '../sceneButton'
import { SceneWindow } from '../sceneWindow'
import { useSceneFocus } from '../useSceneFocus'

//
// Constants.
//

const TIMES = ['dev.before', 'dev.start', 'dev.saved', 'dev.now'] as const
const EVENTS = ['dev.snapshot', 'dev.starts', 'dev.snapshot', 'dev.removes'] as const
const FILES = ['tests', 'lock', 'cargo', 'readme', 'rust'] as const

//
// Style.
//

const Stage = tiwi.div`
  av-stage
  av-rewind
`

const Row = tiwi.div`
  av-file-row
`

const Folder = tiwi.div`
  av-folder
`

const Log = tiwi.ol`
  av-events
`

const Panel = tiwi.div`
  av-timeline
`

const Result = tiwi.div`
  av-recovered
`

const Note = tiwi.p`
  av-caption
  av-fine
`

//
// Component.
//

export const AgentRewind: FC = () => {
  const t = useTranslations()
  const [index, setIndex] = useState(2)
  const [restored, setRestored] = useState<number>()
  const scene = useSceneFocus()
  const times = TIMES.map(key => t(key))
  const events = EVENTS.map(key => t(key))
  const isMissing = index === 3 && restored === undefined
  const select = (value: number) => {
    setRestored(undefined)
    setIndex(value)
  }

  return (
    <>
      <Stage ref={scene}>
        <SceneWindow title={t('dev.atlas')}>
          <Row><span>{t('dev.name')}</span><span>{t('dev.modified')}</span><span>{t('dev.state')}</span></Row>
          <Row><span>{t('dev.crates')}</span><span>{t('dev.yesterday')}</span></Row>
          <Folder aria-hidden={isMissing} data-restored={restored !== undefined}>
            <Row><span>{t('dev.migrations')}</span><span>{t('dev.changed')}</span></Row>
            <Row><span>{t('dev.regions')}</span><span>{t('dev.added')}</span><span>{t('dev.uncommitted')}</span></Row>
            <Row><span>{t('dev.backfill')}</span><span>{t('dev.changed')}</span><span>{t('dev.uncommitted')}</span></Row>
          </Folder>
          <div>
            {FILES.map(file => (
              <Row key={file}>
                <span>{t(`dev.${file}`)}</span>
                <span>{t(file === 'tests' && index >= 2 ? 'dev.fixed' : 'dev.yesterday')}</span>
              </Row>
            ))}
          </div>
        </SceneWindow>
        <Log>
          {events.map((event, i) => (
            <li key={times[i]} aria-current={i === index ? 'step' : undefined}>
              <time>{times[i]}</time><span>{inlineCode(event)}</span>
            </li>
          ))}
        </Log>
        <Panel>
          <RewindTrack label={t('developers.one.label')} stops={times}
            descriptions={events.map((event, i) => `${times[i]} ${event.replaceAll('`', '')}`)}
            index={index} onIndexChange={select}
          />
          <Result aria-live="polite">
            {restored !== undefined ? (
              <>
                <p>{inlineCode(t('dev.restored', { time: times[restored] }))}</p>
                <Replay onReplay={() => select(2)} />
              </>
            ) : (
              <SceneButton isDefault isDisabled={index % 2 === 1}
                onClick={() => {
                  setRestored(index)
                  setIndex(3)
                }}
              >{t('dev.restore')}</SceneButton>
            )}
          </Result>
        </Panel>
      </Stage>
      <Note>{t('dev.note')}</Note>
    </>
  )
}
