import { useRef, useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import { Toggle } from '@base-ui/react/toggle'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { SceneWindow } from '../sceneWindow'

//
// Style.
//

const Group = tiwi.div`
  av-lease
`

const List = tiwi.div`
  av-list
`

const Lease = tiwi(Toggle)`
  av-lease-row
`

const Panel = tiwi.div`
  av-peek
`

const Header = tiwi.div`
  av-peek-bar
`

const Close = tiwi(Button)`
  av-close
`

const Page = tiwi.div`
  av-pdf
`

const Hint = tiwi.div`
  av-hint
`

const Key = tiwi(Toggle)`
  av-small-key
`

//
// Component.
//

export const LeasePeek: FC = () => {
  const t = useTranslations()
  const [isOpen, setOpen] = useState(true)
  const row = useRef<HTMLButtonElement>(null)
  const close = () => {
    setOpen(false)
    row.current?.focus({ preventScroll: true })
  }

  return (
    <Group role="group" tabIndex={0} aria-label={t('apple.lease')}
      onKeyDown={event => {
        if (event.key === 'Escape' && isOpen) {
          close()
        }
        if (event.target === event.currentTarget && event.key === ' ') {
          event.preventDefault()
          if (!event.repeat) {
            setOpen(!isOpen)
          }
        }
      }}
    >
      <SceneWindow title={t('apple.apartment')}>
        <List>
          {(['apple.deposit', 'apple.plan', 'apple.inventory', 'apple.keys'] as const).map(key => <p key={key}>{t(key)}</p>)}
          <Lease ref={row} pressed={isOpen} onPressedChange={setOpen}>{t('apple.lease')}</Lease>
        </List>
      </SceneWindow>
      <Panel aria-hidden={!isOpen} inert={!isOpen}>
        <Header>
          <Close aria-label={t('audience.close')} onClick={close}>×</Close>
          <strong>{t('apple.lease')}</strong>
          <span>{t('apple.page')}</span>
        </Header>
        <Page>
          <p>{t('apple.before')}</p>
          <p>{t('apple.clause')}</p>
          <p>{t('apple.after')}</p>
        </Page>
      </Panel>
      <Hint>
        <Key pressed={isOpen} onPressedChange={setOpen}>{t('apple.space')}</Key>
        <span aria-live="polite">{t(isOpen ? 'apple.close' : 'apple.open')}</span>
      </Hint>
    </Group>
  )
}
