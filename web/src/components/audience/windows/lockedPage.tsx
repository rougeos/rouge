import { useState, type FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { MenuBar } from '../../scene/menuBar'
import { Replay } from '../../scene/replay'
import { SceneButton } from '../sceneButton'
import { SceneWindow } from '../sceneWindow'
import { useSceneFocus } from '../useSceneFocus'

//
// Style.
//

const Desktop = tiwi.div`
  av-lock
`

const Warning = tiwi.div`
  av-warning
`

const Status = tiwi.span`
  sr-only
`

//
// Component.
//

export const LockedPage: FC = () => {
  const t = useTranslations()
  const [state, setState] = useState<'full' | 'window' | 'closed'>('full')
  const scene = useSceneFocus()

  return (
    <Desktop ref={scene} data-state={state}>
      {state !== 'full' ? <MenuBar app={t(state === 'closed' ? 'win.files' : 'win.cosmos')} clock={t('win.clock')} /> : undefined}
      <Warning role="img" aria-label={t('win.fake')} aria-hidden={state !== 'full'}>{t('win.locked')}</Warning>
      {state === 'full' ? (
        <SceneButton onClick={() => setState('window')}>{t('win.desktop')}</SceneButton>
      ) : state === 'window' ? (
        <SceneWindow title={t('win.cosmos')} onClose={() => setState('closed')}>
          <Warning role="img" aria-label={t('win.fake')}>{t('win.locked')}</Warning>
        </SceneWindow>
      ) : <Replay onReplay={() => setState('full')} />}
      <Status aria-live="polite">{state === 'closed' ? t('win.closed') : state === 'window' ? t('win.cosmos') : undefined}</Status>
    </Desktop>
  )
}
