import type { FC } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { AUDIENCES, BRAND, type AudienceId } from '../../brand'
import { useLocale } from '../../i18n'

//
// Props.
//

interface AudienceSwitcherProps {
  readonly audience: AudienceId
}

//
// Style.
//

const Bar = tiwi.nav`
  site-frame
  av-switcher
`

const Prefix = tiwi.span`
  av-prefix
`

const Choice = tiwi(Link)`
  av-choice
`

const Full = tiwi.span`
  hidden
  md:inline
`

const Short = tiwi.span`
  md:hidden
`

//
// Component.
//

export const AudienceSwitcher: FC<AudienceSwitcherProps> = props => {
  const { audience } = props
  const { t, localize } = useLocale()

  return (
    <Bar aria-label={t('audience.choose')}>
      <Prefix>{t('audience.prefix', { brand: BRAND.name })}</Prefix>
      {AUDIENCES.map(item => (
        <Choice key={item.id} to={localize(item.href)} aria-current={item.id === audience ? 'page' : undefined}>
          <Full>{t(item.labelKey)}</Full>
          <Short>{t(item.shortLabelKey)}</Short>
        </Choice>
      ))}
    </Bar>
  )
}
