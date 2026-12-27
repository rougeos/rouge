import { useRef, useState, type FC } from 'react'
import { Toggle } from '@base-ui/react/toggle'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { SceneWindow } from '../sceneWindow'
import { PeekPanel } from './peekPanel'

//
// Constants.
//

const DOCUMENT = 'M2.5 1.25h5.75l3.25 3.25v8.25h-9ZM8 1.5v3.25h3.25M5 7.5h4M5 10h3'
const FOLDER = 'M1 3.5A1.25 1.25 0 0 1 2.25 2.25H5.5L7 4h4.75A1.25 1.25 0 0 1 13 5.25v5.25a1.25 1.25 0 0 1-1.25 1.25h-9.5A1.25 1.25 0 0 1 1 10.5Z'

//
// Style.
//

const Group = tiwi.div`
  av-lease
`

const Sidebar = tiwi.div`
  av-favorites
`

const Icon = tiwi.svg`
  av-file-icon
`

const List = tiwi.div`
  av-list
`

const Lease = tiwi(Toggle)`
  av-lease-row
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
        <Sidebar aria-hidden="true">
          <strong>{t('apple.favorites')}</strong>
          {(['apple.home', 'apple.desktop', 'apple.documents', 'apple.apartment'] as const).map(key => (
            <p key={key} data-selected={key === 'apple.apartment'}>
              <Icon width="14" height="14" viewBox="0 0 14 14"><path d={FOLDER} /></Icon>
              {t(key)}
            </p>
          ))}
        </Sidebar>
        <List>
          {(['apple.deposit', 'apple.plan', 'apple.inventory', 'apple.keys'] as const).map(key => (
            <p key={key}>
              <Icon width="14" height="14" viewBox="0 0 14 14" aria-hidden="true"><path d={DOCUMENT} /></Icon>
              {t(key)}
            </p>
          ))}
          <Lease ref={row} pressed={isOpen} aria-controls="lease-peek" onPressedChange={setOpen}>
            <Icon width="14" height="14" viewBox="0 0 14 14" aria-hidden="true"><path d={DOCUMENT} /></Icon>
            {t('apple.lease')}
          </Lease>
        </List>
      </SceneWindow>
      <PeekPanel id="lease-peek" title={t('apple.lease')} detail={t('apple.page')} isOpen={isOpen} onClose={close}>
        <Page>
          <p>{t('apple.before')}</p>
          <p>{t('apple.clause')}</p>
          <p>{t('apple.after')}</p>
        </Page>
      </PeekPanel>
      <Hint>
        <Key pressed={isOpen} aria-controls="lease-peek" onPressedChange={setOpen}>{t('apple.space')}</Key>
        <span aria-live="polite">{t(isOpen ? 'apple.close' : 'apple.open')}</span>
      </Hint>
    </Group>
  )
}
