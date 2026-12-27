import type { FC } from 'react'
import { Switch } from '@base-ui/react/switch'
import tiwi from 'tiwi'

//
// Props.
//

interface PermissionSwitchProps {
  readonly label: string
  readonly status?: string
  readonly isChecked: boolean
  readonly onChange: (isChecked: boolean) => void
}

//
// Style.
//

const Row = tiwi.label`
  av-permission
`

const Track = tiwi(Switch.Root)`
  av-switch
`

const Thumb = tiwi(Switch.Thumb)`
  av-switch-thumb
`

//
// Component.
//

export const PermissionSwitch: FC<PermissionSwitchProps> = props => {
  const { label, status, isChecked, onChange } = props

  return (
    <Row>
      {label}
      <span aria-hidden="true">{status}</span>
      <Track aria-label={label} checked={isChecked} onCheckedChange={onChange}><Thumb /></Track>
    </Row>
  )
}
