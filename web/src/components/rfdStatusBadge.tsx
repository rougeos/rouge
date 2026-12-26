import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import type { MessageKey } from '../i18n'
import type { RfdStatus } from '../lib/rfds'

//
// Constants.
//

const STATUS_LABEL_KEYS: Record<RfdStatus, MessageKey> = {
  decided: 'rfds.status.decided',
  refined: 'rfds.status.refined',
  superseded: 'rfds.status.superseded',
  reversed: 'rfds.status.reversed',
}

//
// Props.
//

interface RfdStatusBadgeProps {
  readonly status: RfdStatus
  readonly isPill?: boolean
}

//
// Style.
//

const Badge = tiwi.span`
  inline-flex
  shrink-0
  items-center
  gap-1.5
  text-xs
  font-medium
  whitespace-nowrap

  ${{
    pill: `
      rounded-full
      bg-surface-1
      px-3
      py-1
      shadow-xs
    `,
  }}
`

const Dot = tiwi.span`
  h-1.5
  w-1.5
  shrink-0
  rounded-full

  ${{
    status: {
      decided: `
        bg-positive
      `,
      refined: `
        bg-warning
      `,
      superseded: `
        bg-fill-5
      `,
      reversed: `
        bg-danger
      `,
    },
  }}
`

//
// Component.
//

export const RfdStatusBadge: FC<RfdStatusBadgeProps> = props => {
  const { status, isPill } = props
  const t = useTranslations()

  return (
    <Badge $pill={isPill}>
      <Dot $status={status} aria-hidden="true" />
      <span>{t(STATUS_LABEL_KEYS[status])}</span>
    </Badge>
  )
}
