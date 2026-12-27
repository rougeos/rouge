import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'

//
// Style.
//

const Menu = tiwi.ul`
  av-zoom
`

const Shortcut = tiwi.span`
  av-shortcut
`

//
// Component.
//

export const ZoomMenu: FC = () => {
  const t = useTranslations()

  return (
    <Menu>
      {(['apple.zoomIn', 'apple.zoomOut', 'apple.actual'] as const).map((key, i) => (
        <li key={key}>
          {t(key)}
          <Shortcut>
            <svg role="img" aria-label={t('apple.command')} width="13" height="13" viewBox="0 0 16 16" stroke="currentColor" strokeWidth="1.4" fill="none">
              <path d="M5.5 5.5h-2a2 2 0 1 1 2-2v9a2 2 0 1 1-2-2h9a2 2 0 1 1-2 2v-9a2 2 0 1 1 2 2Z" />
            </svg>
            {['+', '−', '0'][i]}
          </Shortcut>
        </li>
      ))}
    </Menu>
  )
}
