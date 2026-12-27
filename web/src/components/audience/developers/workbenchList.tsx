import { useState, type FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { Replay } from '../../scene/replay'
import { inlineCode } from '../chapter'
import { SceneButton } from '../sceneButton'
import { SceneDialog } from '../sceneDialog'
import { SceneWindow } from '../sceneWindow'
import { useSceneFocus } from '../useSceneFocus'

//
// Style.
//

const Scene = tiwi.div`
  av-workbench
`

const Project = tiwi.div`
  av-project
`

const Folders = tiwi.div`
  av-projects
`

const Actions = tiwi.div`
  av-buttons
`

const Status = tiwi.p`
  sr-only
`

//
// Component.
//

export const WorkbenchList: FC = () => {
  const t = useTranslations()
  const [state, setState] = useState<'ask' | 'deleted' | 'cancelled'>('ask')
  const scene = useSceneFocus()

  return (
    <Scene ref={scene} data-state={state}>
      <SceneWindow title={t('dev.workbench')}>
        {(['dev.client', 'dev.atlas'] as const).map((key, index) => (
          <Project key={key} aria-hidden={index === 0 && state === 'deleted'}>
            <div><strong>{t(key)}</strong>{t(index ? 'dev.nightly' : 'dev.node')}</div>
            {t('dev.running')}
          </Project>
        ))}
        <Folders>
          <p>{t('dev.projects')}</p>
          <div>{t('dev.client')}/</div>
          <div>{t('dev.atlas')}/</div>
        </Folders>
      </SceneWindow>
      <Status aria-live="polite">{state === 'deleted' ? t('dev.deleted') : undefined}</Status>
      {state === 'ask' ? (
        <SceneDialog message={t('dev.delete')}>
          <p>{inlineCode(t('dev.detail'))}</p>
          <Actions>
            <SceneButton isDefault onClick={() => setState('cancelled')}>{t('dev.cancel')}</SceneButton>
            <SceneButton isDestructive onClick={() => setState('deleted')}>{t('dev.remove')}</SceneButton>
          </Actions>
        </SceneDialog>
      ) : <Replay onReplay={() => setState('ask')} />}
    </Scene>
  )
}
