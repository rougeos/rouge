import type { FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import { APPEARANCE_OPTIONS, useAppearance } from '../lib/appearance'

//
// Style.
//

const Cycle = tiwi(Button)`
  site-focus
  grid
  size-11
  place-items-center
  rounded-full
  text-secondary
  hover:text-primary
  md:size-8
  md:hover:bg-fill-1
`

const Glyph = tiwi.svg`
  size-[18px]
  md:size-4
`

//
// Component.
//

export const AppearanceSwitch: FC = () => {
  const t = useTranslations()
  const [appearance, setAppearance] = useAppearance()
  const next = APPEARANCE_OPTIONS[(APPEARANCE_OPTIONS.indexOf(appearance) + 1) % APPEARANCE_OPTIONS.length]
  const label = t('shell.appearanceCycle', {
    current: t(`shell.appearance.${appearance}`),
    next: t(`shell.appearance.${next}`),
  })

  return (
    <Cycle type="button" aria-label={label} title={label} onClick={() => setAppearance(next)}>
      <Glyph viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
        {appearance === 'system' ? (
          <>
            <rect x="1.5" y="3" width="17" height="11.5" rx="2" />
            <path d="M10 14.5v3m-3 0h6" />
          </>
        ) : appearance === 'light' ? (
          <>
            <circle cx="10" cy="10" r="3.8" />
            <path d="M10 1v2m0 14v2M1 10h2m14 0h2M3.64 3.64l1.41 1.41m9.9 9.9 1.41 1.41m0-12.72-1.41 1.41m-9.9 9.9-1.41 1.41" />
          </>
        ) : (
          <path d="M17.8 12.3A8 8 0 0 1 7.7 2.2a8 8 0 1 0 10.1 10.1Z" />
        )}
      </Glyph>
    </Cycle>
  )
}
