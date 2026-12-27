import type { FC, ReactNode } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'

//
// Props.
//

interface PeekPanelProps {
  readonly id: string
  readonly title: string
  readonly detail?: string
  readonly isOpen: boolean
  readonly children: ReactNode
  readonly onClose: () => void
}

//
// Style.
//

const Panel = tiwi.div`
  av-peek
`

const Header = tiwi.div`
  av-peek-bar
`

const Close = tiwi(Button)`
  av-close
`

//
// Component.
//

export const PeekPanel: FC<PeekPanelProps> = props => {
  const { id, title, detail, isOpen, children, onClose } = props
  const t = useTranslations()

  return (
    <Panel id={id} role="group" aria-label={title} aria-hidden={!isOpen} inert={!isOpen}>
      <Header>
        <Close aria-label={t('audience.close')} title={t('audience.close')} onClick={onClose}>
          <svg width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="1.35" strokeLinecap="round" aria-hidden="true">
            <path d="m2 2 8 8M10 2l-8 8" />
          </svg>
        </Close>
        <strong>{title}</strong>
        {detail ? <span>{detail}</span> : undefined}
      </Header>
      {children}
    </Panel>
  )
}
