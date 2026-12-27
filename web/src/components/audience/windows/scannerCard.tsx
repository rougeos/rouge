import { useState, type FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { Replay } from '../../scene/replay'
import { PermissionSwitch } from '../permissionSwitch'
import { SceneButton } from '../sceneButton'
import { SceneWindow } from '../sceneWindow'
import { useSceneFocus } from '../useSceneFocus'

//
// Constants.
//

const PERMISSIONS = ['win.camera', 'win.documents', 'win.microphone'] as const
const INITIAL = [true, true, false]

//
// Style.
//

const Stage = tiwi.div`
  av-scanner
`

const Card = tiwi.div`
  av-access
`

const Title = tiwi.h3`
  av-message
`

const Caption = tiwi.p`
  av-caption
`

//
// Component.
//

export const ScannerCard: FC = () => {
  const t = useTranslations()
  const [isOpen, setOpen] = useState(false)
  const [permissions, setPermissions] = useState(INITIAL)
  const scene = useSceneFocus()
  const allowed = PERMISSIONS.filter((_, i) => permissions[i])

  return (
    <Stage ref={scene} aria-live="polite">
      {isOpen ? (
        <>
          <SceneWindow title={t('win.scanner')}>
            {allowed.length ? allowed.map(key => <p key={key}>{t(key)}</p>) : t('win.noAccess')}
          </SceneWindow>
          <Replay onReplay={() => {
            setPermissions(INITIAL)
            setOpen(false)
          }} />
        </>
      ) : (
        <>
          <Card>
            <Title>{t('win.request')}</Title>
            {PERMISSIONS.map((key, i) => (
              <PermissionSwitch key={key} label={t(key)} status={t(permissions[i] ? 'win.on' : 'win.off')}
                isChecked={permissions[i]} onChange={value => setPermissions(permissions.map((old, j) => i === j ? value : old))}
              />
            ))}
            <SceneButton isDefault onClick={() => setOpen(true)}>{t('win.open')}</SceneButton>
          </Card>
          <Caption>{t('win.interesting')}</Caption>
        </>
      )}
    </Stage>
  )
}
