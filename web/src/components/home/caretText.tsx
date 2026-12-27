import type { FC } from 'react'
import tiwi from 'tiwi'

//
// Props.
//

interface CaretTextProps {
  readonly text: string
}

//
// Style.
//

const LastWord = tiwi.span`
  whitespace-nowrap
`

const Caret = tiwi.span`
  hv-caret
`

//
// Component.
//

export const CaretText: FC<CaretTextProps> = props => {
  const { text } = props
  const split = text.lastIndexOf(' ') + 1

  return (
    <>
      {text.slice(0, split)}
      <LastWord>{text.slice(split)}<Caret aria-hidden="true" /></LastWord>
    </>
  )
}
