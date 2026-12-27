import { useId, type FC, type ReactNode } from 'react'
import tiwi from 'tiwi'

//
// Props.
//

interface SceneDialogProps {
  readonly message: string
  readonly children: ReactNode
}

//
// Style.
//

const Dialog = tiwi.div`
  av-dialog
`

const Title = tiwi.p`
  av-message
`

//
// Component.
//

export const SceneDialog: FC<SceneDialogProps> = props => {
  const { message, children } = props
  const id = useId()

  return (
    <Dialog role="group" aria-labelledby={id}>
      <Title id={id}>{message}</Title>
      {children}
    </Dialog>
  )
}
