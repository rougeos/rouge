import type { FC, ReactNode } from 'react'
import tiwi from 'tiwi'

//
// Props.
//

interface MenuBarProps {
  readonly app: string
  readonly clock: string
  readonly children?: ReactNode
}

//
// Style.
//

const Bar = tiwi.div`
  hv-menu
`

const App = tiwi.strong`
  font-semibold
`

const Clock = tiwi.span`
  tabular-nums
`

//
// Component.
//

export const MenuBar: FC<MenuBarProps> = props => {
  const { app, clock, children } = props

  return (
    <Bar>
      <App>{app}</App>
      {children}
      <Clock>{clock}</Clock>
    </Bar>
  )
}
