import type { FC } from 'react'
import tiwi from 'tiwi'

//
// Props.
//

interface KeycapsProps {
  readonly text: string
}

//
// Style.
//

const Key = tiwi.kbd`cx-key`
const Shortcuts = tiwi.span`whitespace-nowrap`

//
// Component.
//

export const Keycaps: FC<KeycapsProps> = props => {
  const { text } = props

  return text.split(/(⌘[LT](?:[^⌘.]*⌘[LT])?)/).map((part, index) =>
    part.startsWith('⌘') ? (
      <Shortcuts key={index}>
        {part.split(/(⌘[LT])/).map((key, offset) => key.startsWith('⌘') ? <Key key={offset}>{key}</Key> : key)}
      </Shortcuts>
    ) : part,
  )
}
