import { useState, type FC } from 'react'
import { Toggle } from '@base-ui/react/toggle'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductShot } from '../../productShot'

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

const Sheet = tiwi.div`
  av-preview
`

const Header = tiwi.strong`
  av-preview-header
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
  const toggle = (isPressed: boolean) => {
    setOpen(isPressed)
    setHasOpened(true)
    setReady(true)
  }

  return (
    <Scene dir="ltr" data-open={isOpen}
      onKeyDown={event => {
        if (event.key === 'Escape') {
          setOpen(false)
        }
      }}
      onPointerEnter={() => setReady(true)}
      onFocus={() => setReady(true)}
    >
      <Files role="group" tabIndex={0} aria-label={t('apple.files')} aria-controls="preview"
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
      <Sheet id="preview" aria-hidden={!isOpen}>
        <Header>{t('apple.ridge')}</Header>
        <Crop>
          {isReady ? (
            <Shot><ProductShot shotId="preview" alt={t('apple.ridge')} isPriority isFramed={false} /></Shot>
          ) : undefined}
        </Crop>
      </Sheet>
      <Dock>
        <Key pressed={isOpen} aria-controls="preview" onPressedChange={toggle}>{t('apple.space')}</Key>
        <Prompt data-hidden={hasOpened}>{t('apple.prompt')}</Prompt>
      </Dock>
      <Status aria-live="polite">{isOpen ? t('apple.ridge') : undefined}</Status>
    </Scene>
  )
}
