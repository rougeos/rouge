import type { FC, ReactNode } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'

//
// Props.
//

interface SceneButtonProps {
  readonly isDefault?: boolean
  readonly isDisabled?: boolean
  readonly children: ReactNode
  readonly onClick: () => void
}

//
// Style.
//

const Action = tiwi(Button)`
  av-button
`

//
// Component.
//

export const SceneButton: FC<SceneButtonProps> = props => {
  const { isDefault, isDisabled, children, onClick } = props
  return (
    <Action type="button" data-default={isDefault} disabled={isDisabled} onClick={onClick}>{children}</Action>
  )
}
