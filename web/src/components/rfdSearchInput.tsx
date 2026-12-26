import type { ChangeEvent, FC } from 'react'
import { Button as BaseButton } from '@base-ui/react/button'
import { Input as BaseInput } from '@base-ui/react/input'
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

const FieldWrapper = tiwi.div`
  relative
  flex
  w-full
  items-center
`

const SearchIcon = tiwi.svg`
  pointer-events-none
  absolute
  start-3
  h-4
  w-4
  text-secondary-solid
`

const StyledInput = tiwi(BaseInput)`
  min-h-11
  w-full
  rounded-lg
  border
  border-line-1
  bg-surface-1
  ps-9
  pe-9
  py-2
  text-sm
  text-primary
  placeholder:text-placeholder
  transition-colors
  hover:border-line-2
  [&::-webkit-search-cancel-button]:hidden

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const ClearButton = tiwi(BaseButton)`
  absolute
  end-1.5
  inline-flex
  h-8
  w-8
  items-center
  justify-center
  rounded-md
  text-secondary
  transition-colors
  hover:bg-fill-1
  hover:text-primary

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const ClearIcon = tiwi.svg`
  h-3.5
  w-3.5
`

//
// Component.
//

export const RfdSearchInput: FC<RfdSearchInputProps> = props => {
  const { value, onChange } = props
  const t = useTranslations()

  const handleChange = (event: ChangeEvent<HTMLInputElement>): void => {
    onChange(event.target.value)
  }

  return (
    <FieldWrapper>
      <SearchIcon
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth={1.75}
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden="true"
      >
        <circle cx="11" cy="11" r="7" />
        <line x1="20" y1="20" x2="16.65" y2="16.65" />
      </SearchIcon>

      <StyledInput
        type="search"
        value={value}
        onChange={handleChange}
        placeholder={t('rfds.filter.searchPlaceholder')}
        aria-label={t('rfds.filter.searchLabel')}
      />

      {value.length > 0 ? (
        <ClearButton
          type="button"
          aria-label={t('rfds.filter.clearSearch')}
          onClick={() => onChange('')}
        >
          <ClearIcon
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth={2}
            strokeLinecap="round"
            aria-hidden="true"
          >
            <line x1="6" y1="6" x2="18" y2="18" />
            <line x1="18" y1="6" x2="6" y2="18" />
          </ClearIcon>
        </ClearButton>
      ) : undefined}
    </FieldWrapper>
  )
}
