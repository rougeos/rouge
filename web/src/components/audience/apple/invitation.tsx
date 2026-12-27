import { useState, type FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { CaretText } from '../../scene/caretText'
import { Replay } from '../../scene/replay'
import { SceneButton } from '../sceneButton'
import { useSceneFocus } from '../useSceneFocus'

//
// Style.
//

const Scene = tiwi.div`
  av-tether
`

const Invite = tiwi.div`
  av-invite
`

const Picture = tiwi.div`
  av-picture
`

const Phone = tiwi.div`
  av-phone
`

const Tablet = tiwi.div`
  av-tablet
`

const Actions = tiwi.div`
  av-buttons
`

const Title = tiwi.p`
  av-value
`

//
// Component.
//

export const Invitation: FC = () => {
  const t = useTranslations()
  const [photo, setPhoto] = useState<'waiting' | 'accepted' | 'declined'>('waiting')
  const [hasPasted, setPasted] = useState(false)
  const scene = useSceneFocus()

  return (
    <Scene ref={scene}>
      <Invite aria-live="polite">
        <Picture>
          {photo === 'accepted' ? <img src="/home/grandpa-laughing.webp" alt={t('apple.phone')} /> : undefined}
        </Picture>
        <Title>{t('apple.birthday')}</Title>
        <p>{t('apple.date')}</p>
        <p><CaretText text={hasPasted ? t('apple.address') : ''} /></p>
      </Invite>
      {photo === 'waiting' ? (
        <Phone>
          <strong>{t('apple.phone')}</strong>
          <Actions>
            <SceneButton onClick={() => setPhoto('declined')}>{t('apple.decline')}</SceneButton>
            <SceneButton isDefault onClick={() => setPhoto('accepted')}>{t('apple.accept')}</SceneButton>
          </Actions>
        </Phone>
      ) : undefined}
      {!hasPasted ? (
        <Tablet>
          <div><strong>{t('apple.address')}</strong>{t('apple.tablet')}</div>
          <SceneButton isDefault onClick={() => setPasted(true)}>{t('apple.paste')}</SceneButton>
        </Tablet>
      ) : undefined}
      {hasPasted && photo !== 'waiting' ? (
        <Replay onReplay={() => {
          setPhoto('waiting')
          setPasted(false)
        }} />
      ) : undefined}
    </Scene>
  )
}
