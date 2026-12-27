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
const Identifier = tiwi.span`cx-mono`

//
// Component.
//

export const Keycaps: FC<KeycapsProps> = props => {
  const { text } = props

  return text.split(/(⌘[LT]|\bMIT\b)/).map((part, index) => {
    if (part === 'MIT') {
      return <Identifier key={index}>{part}</Identifier>
    }
    return part.startsWith('⌘') ? <Key key={index}>{part}</Key> : part
  })
}
