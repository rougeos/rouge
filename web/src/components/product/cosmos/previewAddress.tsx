import { useId, useRef, useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import type { PageId } from './previewPage'
import { TabIcon } from './tabIcon'

//
// Props.
//

interface PreviewAddressProps {
  readonly pages: readonly PageId[]
  readonly page: PageId
  readonly onSelect: (page: PageId) => void
}

//
// Style.
//

const Box = tiwi.div`
  relative
  flex
  h-9
  min-w-0
  max-w-xl
  flex-1
  items-center
  gap-2
  rounded-lg
  bg-surface-1/80
  px-3
  shadow-xs
  focus-within:ring-2
  focus-within:ring-focus-ring
`

const Input = tiwi.input`
  h-full
  min-w-0
  flex-1
  truncate
  text-xs
  outline-none
  sm:text-center
  focus:text-start
  max-sm:focus:text-base
`

const Key = tiwi.label`
  hidden
  rounded-box
  bg-fill-2
  px-1.5
  py-0.5
  font-sans
  text-[11px]
  text-secondary
  shadow-2xs
  sm:inline
`

const Results = tiwi.div`
  absolute
  inset-x-0
  top-full
  z-10
  mt-2
  rounded-xl
  bg-surface-1
  p-1.5
  text-start
  text-xs
  shadow-floating
`

const Match = tiwi(Button)`
  flex
  min-h-10
  w-full
  items-center
  gap-2
  rounded-lg
  px-2
  aria-selected:bg-accent-tint
  hover:bg-fill-3
`

const Address = tiwi.span`
  ms-auto
  hidden
  text-secondary
  md:inline
`

const Hint = tiwi.p`
  p-2
  text-secondary
`

//
// Component.
//

export const PreviewAddress: FC<PreviewAddressProps> = props => {
  const { pages, page, onSelect } = props
  const t = useTranslations()
  const input = useRef<HTMLInputElement>(null)
  const fieldId = useId()
  const listId = useId()
  const [query, setQuery] = useState<string>()
  const [highlight, setHighlight] = useState(0)
  const isOpen = query !== undefined
  const matches = pages.filter(id =>
    [t(`cosmos.${id}`), t(`cosmos.${id}.url`)].some(text =>
      text.toLowerCase().includes(query?.trim().toLowerCase() ?? ''),
    ),
  )

  const choose = (id: PageId) => {
    onSelect(id)
    input.current?.blur()
  }

  return (
    <Box>
      <ProductGlyph name={isOpen ? 'search' : 'lock'} size={14} />
      <Input
        ref={input}
        id={fieldId}
        role="combobox"
        aria-label={t('cosmos.search')}
        aria-expanded={isOpen}
        aria-autocomplete="list"
        aria-controls={isOpen ? listId : undefined}
        aria-activedescendant={isOpen && matches[highlight] ? `${listId}-${highlight}` : undefined}
        autoComplete="off"
        spellCheck={false}
        value={query ?? t(`cosmos.${page}.url`)}
        placeholder={t('cosmos.search')}
        onFocus={() => {
          setHighlight(0)
          setQuery('')
        }}
        onBlur={() => setQuery(undefined)}
        onChange={event => {
          setHighlight(0)
          setQuery(event.target.value)
        }}
        onKeyDown={event => {
          if (event.key === 'Escape') {
            event.currentTarget.blur()
          } else if (event.key === 'Enter' && matches[highlight]) {
            choose(matches[highlight])
          } else if (matches.length && (event.key === 'ArrowDown' || event.key === 'ArrowUp')) {
            event.preventDefault()
            const step = event.key === 'ArrowDown' ? 1 : -1
            setHighlight((highlight + step + matches.length) % matches.length)
          }
        }}
      />
      <Key htmlFor={fieldId}><kbd>{t('cosmos.locationKey')}</kbd></Key>
      {isOpen && (
        <Results id={listId} role="listbox" aria-label={t('cosmos.tabs')}>
          {matches.map((id, index) => (
            <Match
              key={id}
              id={`${listId}-${index}`}
              role="option"
              aria-selected={index === highlight}
              tabIndex={-1}
              onMouseDown={event => event.preventDefault()}
              onClick={() => choose(id)}
            >
              <TabIcon page={id} />
              {t(`cosmos.${id}`)}
              <Address>{t(`cosmos.${id}.url`)}</Address>
            </Match>
          ))}
          {!matches.length && <Hint role="status">{t('cosmos.empty')}</Hint>}
        </Results>
      )}
    </Box>
  )
}
