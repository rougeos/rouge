import type { FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'

//
// Props.
//

interface ReplayProps {
  readonly onReplay: () => void
}

//
// Style.
//

const Control = tiwi(Button)`
  hv-replay
`

const Glyph = tiwi.svg`
  size-4
`

//
// Component.
//

export const Replay: FC<ReplayProps> = props => {
  const { onReplay } = props
  const t = useTranslations()

  return (
    <Control data-replay="" type="button" aria-label={t('home.replay')} title={t('home.replay')} onClick={onReplay}>
      <Glyph viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
        <path d="M3 3v5h5M3.4 8a7 7 0 1 1 .4 5" />
      </Glyph>
    </Control>
  )
}
