import { useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import { ADDRESSES, PROFILES, type Page, type Profile } from './demo'
import { SiteIcon } from './siteIcon'

//
// Props.
//

interface CommandPaletteProps {
  readonly profile: Profile
  readonly isMatrix: boolean
  readonly onVisit: (page: Page) => void
}

//
// Style.
//

const Palette = tiwi.div`
  cx-popover
  cx-palette
`
const Search = tiwi.label`cx-search`
const Field = tiwi.input`min-w-0`
const Row = tiwi(Button)`cx-result`
const Address = tiwi.span`cx-mono`

//
// Component.
//

export const CommandPalette: FC<CommandPaletteProps> = props => {
  const { profile, isMatrix, onVisit } = props
  const t = useTranslations()
  const [query, setQuery] = useState(isMatrix ? 'rye' : '')
  const options: Page[] = profile === 'personal'
    ? ['kettle', 'timetable', 'booking', 'rye']
    : [PROFILES[profile].start]
  const results = options.filter(page =>
    `${t(`demo.${page}`)} ${ADDRESSES[page]}`.toLowerCase().includes(query.trim().toLowerCase()),
  )

  return (
    <Palette role="group" aria-label={t('demo.palette')}>
      <Search>
        <ProductGlyph name="search" size={16} />
        <Field
          aria-label={t('demo.search')}
          placeholder={t('demo.search')}
          value={query}
          onChange={event => setQuery(event.target.value)}
          onKeyDown={event => {
            if (event.key === 'Enter' && results.length > 0) {
              onVisit(results[0])
            }
          }}
        />
      </Search>
      {results.map(page => (
        <Row key={page} onClick={() => onVisit(page)}>
          <SiteIcon tab={page === 'rye' || page === 'sourdough' ? 'kettle' : page} />
          {t(`demo.${page}`)}
          <Address>{ADDRESSES[page]}</Address>
        </Row>
      ))}
      {!results.length && <p>{t('demo.empty')}</p>}
    </Palette>
  )
}
