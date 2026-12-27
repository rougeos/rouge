import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'

//
// Constants.
//

const KEYS = [
  ['launch', 'commandSpace'],
  ['open', 'commandOpen'],
  ['peek', 'space'],
  ['parent', 'commandUp'],
  ['close', 'commandClose'],
] as const

//
// Props.
//

interface ShortcutTableProps {
  readonly isCompact?: boolean
}

//
// Style.
//

const Table = tiwi.table`
  w-full
  text-start
  text-[.94em]
`

const Action = tiwi.th`
  py-[2.5cqi]
  text-start
  font-normal
  ${{
    compact: 'py-[1.1cqi]',
  }}
`

const Line = tiwi.tr`
  border-y
  border-line-1
`

const Key = tiwi.td`
  text-end
  font-mono
  text-[.96em]
  font-medium
  whitespace-nowrap
`

//
// Component.
//

export const ShortcutTable: FC<ShortcutTableProps> = props => {
  const { isCompact } = props
  const t = useTranslations()

  return (
    <Table aria-label={t('guide.controls.first')}>
      <tbody>
        {KEYS.map(([action, key]) => (
          <Line key={action}>
            <Action scope="row" $compact={isCompact}>{t(`guide.keys.${action}`)}</Action>
            <Key><kbd>{t(`guide.keys.${key}`)}</kbd></Key>
          </Line>
        ))}
      </tbody>
    </Table>
  )
}
