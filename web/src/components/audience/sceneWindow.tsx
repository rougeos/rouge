import type { FC, ReactNode } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'

//
// Props.
//

interface SceneWindowProps {
  readonly title: string
  readonly subtitle?: string
  readonly label?: string
  readonly children: ReactNode
  readonly onClose?: () => void
}

//
// Style.
//

const Frame = tiwi.div`
  av-window
`

const Title = tiwi.div`
  av-bar
`

const Close = tiwi(Button)`
  av-close
`

const Subtitle = tiwi.span`
  av-subtitle
`

const Content = tiwi.div`
  av-content
`

//
// Component.
//

export const SceneWindow: FC<SceneWindowProps> = props => {
  const { title, subtitle, label, children, onClose } = props
  const t = useTranslations()

  return (
    <Frame role="group" aria-label={label ?? title}>
      <Title>
        {onClose ? <Close aria-label={t('audience.close')} onClick={onClose}>×</Close> : undefined}
        <strong>{title}</strong>
        {subtitle ? <Subtitle>{subtitle}</Subtitle> : undefined}
      </Title>
      <Content>{children}</Content>
    </Frame>
  )
}
