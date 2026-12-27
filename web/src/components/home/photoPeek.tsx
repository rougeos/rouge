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

const Panel = tiwi.div`
  hv-inspector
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

const File = tiwi.strong`
  hv-photo-name
`

const Details = tiwi.dl`
  hv-details
`

const Type = tiwi.span`
  hv-type
`

//
// Component.
//

export const PhotoPeek: FC<PhotoPeekProps> = props => {
  const { status } = props
  const t = useTranslations()
  const [isOpen, setIsOpen] = useState(true)
  const isMoved = status === 'moved'
  const isInArchive = isMoved || status === 'missing'

  return (
    <Sheet data-status={status}>
      <Panel>
        <Title>
          {isMoved ? (
            <Toggle type="button" aria-expanded={isOpen} onClick={() => setIsOpen(!isOpen)}>
              {t('home.lake.peek')}<Key>{t('home.lake.space')}</Key>
            </Toggle>
          ) : t('home.folders.rewind')}
          <span>{status === 'past' ? t('home.lake.folder') : t(`home.lake.${status}`)}</span>
        </Title>
        {status !== 'missing' && (
          <>
            <File>{t('home.lake.photo')}</File>
            <Type>{t('home.lake.jpeg')} · {t('home.lake.fileSize', { size: 3.4 })}</Type>
            {isOpen && (
              <Details>
                <dt>{t('home.lake.captured')}</dt><dd>{t('home.lake.taken')}</dd>
                <dt>{t('home.lake.dimensions')}</dt><dd>{t('home.lake.resolution')}</dd>
                <dt>{t('home.lake.location')}</dt><dd>{t(isInArchive ? 'home.lake.archive' : 'home.lake.folder')}</dd>
              </Details>
            )}
          </>
        )}
      </Panel>
    </Sheet>
  )
}
