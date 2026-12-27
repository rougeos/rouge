import { useRef, useState, type FC } from 'react'
import { Toggle } from '@base-ui/react/toggle'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductShot } from '../../productShot'
import { PeekPanel } from './peekPanel'

//
// Style.
//

const Status = tiwi.span`
  sr-only
`

const Scene = tiwi.div`
  av-space
`

const Files = tiwi.div`
  av-files
`

const Shot = tiwi.div`
  av-shot
`

const Selection = tiwi.div`
  av-selection
`

const Crop = tiwi.div`
  av-crop
`

const Dock = tiwi.div`
  av-key-dock
`

const Key = tiwi(Toggle)`
  av-key
`

const Prompt = tiwi.p`
  av-caption
`

//
// Component.
//

export const SpaceHero: FC = () => {
  const t = useTranslations()
  const [isOpen, setOpen] = useState(false)
  const [hasOpened, setHasOpened] = useState(false)
  const [isReady, setReady] = useState(false)
  const files = useRef<HTMLDivElement>(null)
  const close = () => {
    setOpen(false)
    files.current?.focus({ preventScroll: true })
  }
  const toggle = (isPressed: boolean) => {
    setOpen(isPressed)
    setHasOpened(true)
    setReady(true)
  }

  return (
    <Scene dir="ltr" data-open={isOpen}
      onKeyDown={event => {
        if (event.key === 'Escape' && isOpen) {
          close()
        }
      }}
      onPointerEnter={() => setReady(true)}
      onFocus={() => setReady(true)}
    >
      <Files ref={files} role="group" tabIndex={0} aria-label={t('apple.files')} aria-controls="ridge-peek"
        onKeyDown={event => {
          if (event.key === ' ') {
            event.preventDefault()
            if (!event.repeat) {
              toggle(!isOpen)
            }
          }
        }}
        onClick={event => {
          event.currentTarget.focus({ preventScroll: true })
          toggle(!isOpen)
        }}
      >
        <Shot>
          <ProductShot shotId="files" alt={t('apple.files')} isPriority isFramed={false} />
          <Selection />
        </Shot>
      </Files>
      <PeekPanel id="ridge-peek" title={t('apple.ridge')} isOpen={isOpen} onClose={close}>
        <Crop>
          {isReady ? (
            <ProductShot shotId="preview" alt={t('apple.ridge')} isPriority isFramed={false} />
          ) : undefined}
        </Crop>
      </PeekPanel>
      <Dock>
        <Key pressed={isOpen} aria-controls="ridge-peek" onPressedChange={toggle}>{t('apple.space')}</Key>
        <Prompt data-hidden={hasOpened}>{t('apple.prompt')}</Prompt>
      </Dock>
      <Status aria-live="polite">{isOpen ? t('apple.ridge') : undefined}</Status>
    </Scene>
  )
}
