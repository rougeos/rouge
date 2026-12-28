import type { FC } from 'react'
import { Button as BaseButton } from '@base-ui/react/button'
import { Input as BaseInput } from '@base-ui/react/input'
import tiwi from 'tiwi'
import { useHelpTranslations } from '../../i18n/messages/help'
import { MAX_RECOVERY_CODE_LENGTH } from '../../lib/recoveryCodes'

//
// Props.
//

interface CodeLookupFormProps {
  readonly action: string
  readonly defaultCode: string
  readonly heading?: string
  readonly hasSubmittedCode?: boolean
}

//
// Style.
//

const FormCard = tiwi.form`
  space-y-3
  rounded-2xl
  border
  border-line-0
  bg-surface-2
  p-4
  sm:p-5
`

const FormHeading = tiwi.h2`
  text-sm
  font-semibold
  text-primary
`

const FieldLabel = tiwi.label`
  block
  text-xs
  font-medium
  text-primary
`

const InputRow = tiwi.div`
  flex
  flex-col
  gap-2.5
  sm:flex-row
  sm:items-stretch
`

const CodeInput = tiwi(BaseInput)`
  min-h-11
  w-full
  flex-1
  rounded-lg
  border
  border-line-1
  bg-surface-1
  px-3.5
  py-2.5
  font-mono
  text-sm
  text-primary
  placeholder:text-secondary
  transition-colors
  hover:border-line-2

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const ActionsRow = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-2.5
`

const SubmitButton = tiwi(BaseButton)`
  inline-flex
  min-h-11
  flex-1
  items-center
  justify-center
  rounded-lg
  bg-inverse
  px-4
  py-2.5
  text-sm
  font-medium
  text-on-inverse
  transition-opacity
  hover:opacity-85
  active:opacity-75
  sm:flex-none

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const ClearLink = tiwi.a`
  inline-flex
  min-h-11
  items-center
  justify-center
  rounded-lg
  border
  border-line-1
  bg-surface-1
  px-3.5
  py-2.5
  text-sm
  font-medium
  text-secondary
  transition-colors
  hover:bg-fill-1
  hover:text-primary

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const FieldHint = tiwi.p`
  text-xs
  leading-relaxed
  text-secondary
`

//
// Component.
//

export const CodeLookupForm: FC<CodeLookupFormProps> = props => {
  const { action, defaultCode, heading, hasSubmittedCode } = props
  const t = useHelpTranslations()

  return (
    <FormCard method="get" action={action}>
      {heading !== undefined ? <FormHeading>{heading}</FormHeading> : undefined}

      <FieldLabel htmlFor="recovery-code">{t('help.form.label')}</FieldLabel>

      <InputRow>
        <CodeInput
          key={defaultCode}
          id="recovery-code"
          name="code"
          type="text"
          defaultValue={defaultCode}
          placeholder={t('help.form.placeholder')}
          autoComplete="off"
          autoCapitalize="characters"
          spellCheck={false}
          maxLength={MAX_RECOVERY_CODE_LENGTH}
          aria-describedby="recovery-code-hint"
        />

        <ActionsRow>
          <SubmitButton type="submit">{t('help.form.submit')}</SubmitButton>
          {hasSubmittedCode ? <ClearLink href={action}>{t('help.form.clear')}</ClearLink> : undefined}
        </ActionsRow>
      </InputRow>

      <FieldHint id="recovery-code-hint">{t('help.form.hint')}</FieldHint>
    </FormCard>
  )
}
