import { useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'

//
// Props.
//

interface PhotoPeekProps {
  readonly status: 'moved' | 'past' | 'restored' | 'missing'
}

//
// Style.
//

const Sheet = tiwi.div`
  hv-peek
`

const Title = tiwi.div`
  hv-peek-title
`

const Toggle = tiwi(Button)`
  hv-space
`

const Key = tiwi.kbd`
  hv-key
`

const Photo = tiwi.img`
  hv-photo
`

const Caption = tiwi.div`
  hv-photo-caption
`

//
// Component.
//

export const PhotoPeek: FC<PhotoPeekProps> = props => {
  const { status } = props
  const t = useTranslations()
  const [isOpen, setIsOpen] = useState(true)
  const isMoved = status === 'moved'

  return (
    <Sheet data-status={status}>
      <Title>
        {isMoved ? (
          <Toggle type="button" aria-expanded={isOpen} onClick={() => setIsOpen(!isOpen)}>
            {t('home.lake.peek')}<Key>{t('home.lake.space')}</Key>
          </Toggle>
        ) : t('home.folders.rewind')}
        <span aria-live="polite">{status === 'past' ? t('home.lake.folder') : t(`home.lake.${status}`)}</span>
      </Title>
      {isOpen && (
        <>
          <Photo src="/home/grandpa-laughing.webp" width={1152} height={864} loading="lazy" alt={t('home.lake.description')} />
          <Caption><strong>{t('home.lake.photo')}</strong> · {t('home.lake.taken')}</Caption>
        </>
      )}
    </Sheet>
  )
}
