import { useState, type FC } from 'react'
import { Input } from '@base-ui/react/input'
import { Radio } from '@base-ui/react/radio'
import { RadioGroup } from '@base-ui/react/radio-group'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { Replay } from '../../scene/replay'
import { SceneButton } from '../sceneButton'
import { useSceneFocus } from '../useSceneFocus'

//
// Constants.
//

const NETWORKS = ['win.bookcase', 'win.neighbor', 'win.printer'] as const

//
// Style.
//

const Sheet = tiwi.div`
  av-setup
`

const Step = tiwi.div`
  av-step
`

const Title = tiwi.h3`
  av-door-title
`

const Networks = tiwi(RadioGroup)`
  av-networks
`

const Network = tiwi(Radio.Root)`
  av-network
`

const Actions = tiwi.div`
  av-buttons
`

const Note = tiwi.p`
  av-caption
`

const Field = tiwi(Input)`
  av-name
`

const Password = tiwi.div`
  av-password
`

//
// Component.
//

export const OfflineSetup: FC = () => {
  const t = useTranslations()
  const [index, setIndex] = useState(0)
  const [step, setStep] = useState<'choose' | 'account' | 'done'>('choose')
  const [isOffline, setOffline] = useState(false)
  const [name, setName] = useState('')
  const scene = useSceneFocus()
  const next = (shouldStayOffline: boolean) => {
    setOffline(shouldStayOffline)
    setStep('account')
  }

  return (
    <Sheet ref={scene} data-state={step} aria-live="polite">
      <Step key={step}>
        {step === 'choose' ? (
          <>
            <Title id="network">{t('win.network')}</Title>
            <Networks aria-labelledby="network" value={index} onValueChange={value => setIndex(Number(value))}>
              {NETWORKS.map((key, i) => (
                <Network key={key} value={i}>
                  {t(key)}
                  <svg width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" aria-hidden="true">
                    <path d="M1 6q8-7 16 0M4 9q5-4.5 10 0M7 12q2-2 4 0M9 15h.01" />
                  </svg>
                </Network>
              ))}
            </Networks>
            <Note>{t('win.detail')}</Note>
            <Actions>
              <SceneButton onClick={() => next(false)}>{t('win.join')}</SceneButton>
              <SceneButton onClick={() => next(true)}>{t('win.offline')}</SceneButton>
            </Actions>
          </>
        ) : step === 'account' ? (
          <>
            <Title>{t('win.account')}</Title>
            <label>
              {t('win.name')}
              <Field autoComplete="off" maxLength={32} value={name} onValueChange={setName}
                onKeyDown={event => {
                  if (event.key === 'Enter' && name.trim()) {
                    setStep('done')
                  }
                }}
              />
            </label>
            <Password>{t('win.password')}<span aria-hidden="true">••••••••</span></Password>
            <Note>{isOffline ? t('win.disconnected') : t(NETWORKS[index])}</Note>
            <SceneButton isDefault isDisabled={!name.trim()} onClick={() => setStep('done')}>{t('win.continue')}</SceneButton>
          </>
        ) : (
          <>
            <Title>{t('win.hello', { name: name.trim() })}</Title>
            <Replay onReplay={() => {
              setName('')
              setIndex(0)
              setStep('choose')
            }} />
          </>
        )}
      </Step>
    </Sheet>
  )
}
