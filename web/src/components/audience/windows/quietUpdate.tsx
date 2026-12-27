import { useEffect, useState, type FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { MenuBar } from '../../scene/menuBar'
import { Replay } from '../../scene/replay'
import { SceneButton } from '../sceneButton'
import { SceneWindow } from '../sceneWindow'
import { TimeSwitch } from '../timeSwitch'
import { useSceneFocus } from '../useSceneFocus'

//
// Style.
//

const Stage = tiwi.div`
  av-stage
  av-update
`

const Form = tiwi.div`
  av-form
`

const Notice = tiwi.div`
  av-notice
`

const Actions = tiwi.div`
  av-buttons
`

//
// Component.
//

export const QuietUpdate: FC = () => {
  const t = useTranslations()
  const [index, setIndex] = useState(0)
  const [isRestarting, setRestarting] = useState(false)
  const [isDismissed, setDismissed] = useState(false)
  const scene = useSceneFocus()
  const show = (value: number) => {
    setRestarting(false)
    setDismissed(false)
    setIndex(value)
  }

  useEffect(() => {
    if (isRestarting) {
      const timer = setTimeout(() => show(1), 640)
      return () => clearTimeout(timer)
    }
  }, [isRestarting])

  return (
    <>
      <Stage ref={scene} data-restarting={isRestarting}>
        <MenuBar app={t('win.preview')} clock={t('win.clock')} />
        <SceneWindow title={t('win.return')}>
          <Form>
            {(['win.income', 'win.expenses', 'win.total'] as const).map(key => <p key={key}>{t(key)}</p>)}
          </Form>
        </SceneWindow>
        <div aria-live="polite">
          {isDismissed ? <Replay onReplay={() => show(0)} /> : (
            <Notice key={index}>
              {t(index ? 'win.previous' : 'win.update')}
              {index ? <SceneButton onClick={() => setDismissed(true)}>{t('win.ok')}</SceneButton> : (
                <Actions>
                  <SceneButton onClick={() => setDismissed(true)}>{t('win.later')}</SceneButton>
                  <SceneButton onClick={() => {
                    if (matchMedia('(prefers-reduced-motion: reduce)').matches) {
                      show(1)
                    } else {
                      setRestarting(true)
                    }
                  }}>{t('win.restart')}</SceneButton>
                </Actions>
              )}
            </Notice>
          )}
        </div>
      </Stage>
      <TimeSwitch label={t('windows-switchers.three.label')} times={[t('win.ready'), t('win.rollback')]}
        index={index} onIndexChange={show}
      />
    </>
  )
}
