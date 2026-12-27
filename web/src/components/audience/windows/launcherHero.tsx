import { useState, type FC } from 'react'
import { Input } from '@base-ui/react/input'
import tiwi from 'tiwi'
import { useLocale } from '../../../i18n'
import files from '../../../../../kit/design/app-icons/com.rougeos.Files.svg'
import mail from '../../../../../kit/design/app-icons/com.rougeos.Mail.svg'
import calendar from '../../../../../kit/design/app-icons/com.rougeos.Calendar.svg'
import settings from '../../../../../kit/design/app-icons/com.rougeos.Settings.svg'

//
// Constants.
//

const APPS = {
  files,
  mail,
  calendar,
  cosmos: '/cosmos/orbit.svg',
  preview: undefined,
  settings,
}
const ITEMS = ['files', 'mail', 'calendar', 'cosmos', 'preview', 'settings', 'budget', 'return', 'notes'] as const

//
// Style.
//

const Panel = tiwi.div`
  av-launcher
`

const Search = tiwi.label`
  av-search
`

const Field = tiwi(Input)`
  av-field
`

const Symbols = tiwi.svg`
  av-icon
`

const Results = tiwi.ul`
  av-results
`

const Image = tiwi.img`
  av-icon
`

const Empty = tiwi.p`
  av-empty
`

const Caption = tiwi.figcaption`
  av-caption
`

//
// Component.
//

export const LauncherHero: FC = () => {
  const { t, locale } = useLocale()
  const [query, setQuery] = useState('')
  const matches = ITEMS.filter(item => query
    ? t(`win.${item}`).toLocaleLowerCase(locale).includes(query.trim().toLocaleLowerCase(locale))
    : item in APPS)

  return (
    <figure>
      <Panel>
        <Search data-empty={!query}>
          <svg width="22" height="22" viewBox="0 0 22 22" fill="none" stroke="currentColor" strokeWidth="1.7" aria-hidden="true">
            <circle cx="9" cy="9" r="6.8" />
            <path d="m14 14 6 6" strokeLinecap="round" />
          </svg>
          <Field value={query} aria-label={t('win.search')} placeholder={t('win.search')} autoComplete="off"
            onValueChange={setQuery}
            onKeyDown={event => {
              if (event.key === 'Escape') {
                setQuery('')
              }
            }}
          />
        </Search>
        <div aria-live="polite">
          {matches.length ? (
            <Results data-filtered={Boolean(query)}>
              {matches.map(item => {
                const icon = APPS[item as keyof typeof APPS]
                return (
                  <li key={item}>
                    {icon ? <Image src={icon} alt="" data-item={item} /> : (
                      <Symbols viewBox="0 0 48 48" stroke="currentColor" strokeWidth="2.5" fill="none" aria-hidden="true">
                        {item === 'preview' ? (
                          <path d="M9 7h30q6 0 6 6v22q0 6-6 6H9q-6 0-6-6V13q0-6 6-6ZM3 16h42" />
                        ) : <path d="M10 4h19l10 10v30H10ZM28 4v12h11M16 23h16m-16 7h16" />}
                      </Symbols>
                    )}
                    {t(`win.${item}`)}
                  </li>
                )
              })}
            </Results>
          ) : <Empty>{t('win.none')}</Empty>}
        </div>
      </Panel>
      <Caption>{t('win.caption')}</Caption>
    </figure>
  )
}
