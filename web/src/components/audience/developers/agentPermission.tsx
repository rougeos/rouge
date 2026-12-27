import { useEffect, useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { MenuBar } from '../../scene/menuBar'
import { Replay } from '../../scene/replay'
import { PermissionSwitch } from '../permissionSwitch'
import { SceneButton } from '../sceneButton'
import { SceneDialog } from '../sceneDialog'
import { SceneWindow } from '../sceneWindow'
import { useSceneFocus } from '../useSceneFocus'

//
// Types.
//

type Phase = 'ask' | 'working' | 'send' | 'sent' | 'refused' | 'unsent' | 'stopped'

//
// Style.
//

const Stage = tiwi.div`
  av-stage
  av-agent
`

const Chip = tiwi.div`
  av-chip
`

const Stop = tiwi(Button)`
  av-stop
`

const Slot = tiwi.div`
  av-slot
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

export const AgentPermission: FC = () => {
  const t = useTranslations()
  const [phase, setPhase] = useState<Phase>('ask')
  const [isCut, setCut] = useState(false)
  const scene = useSceneFocus()
  const isWorking = phase === 'working' || phase === 'send'

  useEffect(() => {
    if (phase === 'working') {
      const timer = setTimeout(() => setPhase('send'), 900)
      return () => clearTimeout(timer)
    }
  }, [phase])

  return (
    <Stage ref={scene} data-state={phase}>
      <MenuBar app={t('dev.release')} clock={t('dev.clock')}>
        {isWorking ? (
          <Chip>
            {isCut ? (
              <svg role="img" aria-label={t('dev.offline')} width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor">
                <circle cx="8" cy="8" r="6" />
                <ellipse cx="8" cy="8" rx="3" ry="6" />
                <path d="M2 8h12M1 1l14 14" />
              </svg>
            ) : undefined}
            {t('dev.working')}
            <Stop onClick={() => setPhase('stopped')}>{t('dev.stop')}</Stop>
          </Chip>
        ) : undefined}
      </MenuBar>
      <SceneWindow title={t('dev.release')}><p>{t('dev.line')}</p></SceneWindow>
      <Slot>
        {phase === 'ask' ? (
          <SceneDialog message={t('dev.ask')}>
            <PermissionSwitch label={t('dev.cut')} isChecked={isCut} onChange={setCut} />
            <Actions>
              <SceneButton isDefault onClick={() => setPhase('refused')}>{t('dev.deny')}</SceneButton>
              <SceneButton onClick={() => setPhase('working')}>{t('dev.allow')}</SceneButton>
            </Actions>
          </SceneDialog>
        ) : phase === 'send' ? (
          <SceneDialog message={t('dev.sendPrompt')}>
            <p>{t('dev.message')}</p>
            <Actions>
              <SceneButton isDefault onClick={() => setPhase('unsent')}>{t('dev.refuse')}</SceneButton>
              <SceneButton onClick={() => setPhase('sent')}>{t('dev.send')}</SceneButton>
            </Actions>
          </SceneDialog>
        ) : !isWorking ? (
          <Replay onReplay={() => {
            setCut(false)
            setPhase('ask')
          }} />
        ) : undefined}
      </Slot>
      <Status aria-live="polite">{t(phase === 'send' ? 'dev.sendPrompt' : `dev.${phase}`)}</Status>
    </Stage>
  )
}
