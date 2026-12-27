import { useEffect, useRef, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import { Input } from '@base-ui/react/input'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'

//
// Props.
//

interface RfdSearchInputProps {
  readonly value: string
  readonly onChange: (nextValue: string) => void
}

//
// Style.
//

const Field = tiwi.div`
  relative
  flex
  min-w-0
  items-center
  text-secondary
  max-md:my-2.5
  md:w-[min(38vw,22rem)]
`

const Magnifier = tiwi.svg`
  pointer-events-none
  absolute
  start-3
  size-4
`

const Search = tiwi(Input)`
  site-focus
  h-11
  w-full
  rounded-md
  border
  border-line-0
  bg-surface-2
  ps-9
  pe-9
  text-sm
  text-primary
  placeholder:text-secondary
  hover:border-line-1
  focus:bg-surface-1
  md:h-9
  [&::-webkit-search-cancel-button]:hidden
`

const Shortcut = tiwi.kbd`
  pointer-events-none
  absolute
  end-2
  hidden
  size-5
  place-items-center
  rounded-box
  border
  border-line-1
  bg-surface-1
  font-mono
  text-code-xs
  lg:grid
`

const Clear = tiwi(Button)`
  site-focus
  absolute
  end-1
  grid
  size-8
  place-items-center
  rounded
  hover:text-primary
`

const Cross = tiwi.svg`
  size-3.5
`

//
// Component.
//

export const RfdSearchInput: FC<RfdSearchInputProps> = props => {
  const { value, onChange } = props
  const t = useTranslations()
  const input = useRef<HTMLInputElement>(null)

  useEffect(() => {
    const onShortcut = (event: KeyboardEvent) => {
      if (event.key !== '/' || event.defaultPrevented || event.ctrlKey || event.metaKey || event.altKey || event.isComposing) {
        return
      }
      if (event.target instanceof Element && event.target.closest('input, textarea, select, [contenteditable], [role="dialog"], [role="listbox"]')) {
        return
      }
      event.preventDefault()
      input.current?.focus()
    }
    window.addEventListener('keydown', onShortcut)
    return () => window.removeEventListener('keydown', onShortcut)
  }, [])

  return (
    <Field>
      <Magnifier viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" aria-hidden="true">
        <circle cx="8.5" cy="8.5" r="6.25" />
        <path d="m13 13 5 5" />
      </Magnifier>
      <Search
        ref={input}
        type="search"
        value={value}
        placeholder={t('rfds.filter.searchPlaceholder')}
        aria-label={t('rfds.filter.searchLabel')}
        aria-keyshortcuts="/"
        onChange={event => onChange(event.target.value)}
      />
      {value ? (
        <Clear
          type="button"
          aria-label={t('rfds.filter.clearSearch')}
          onClick={() => {
            onChange('')
            input.current?.focus()
          }}
        >
          <Cross viewBox="0 0 16 16" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" aria-hidden="true">
            <path d="M3 3l10 10M3 13 13 3" />
          </Cross>
        </Clear>
      ) : (
        <Shortcut aria-hidden="true">/</Shortcut>
      )}
    </Field>
  )
}
