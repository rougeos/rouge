import type { FC, MouseEvent } from 'react'
import { useNavigate } from '@tanstack/react-router'
import tiwi from 'tiwi'

//
// Props.
//

interface RfdProseProps {
  readonly html: string
}

//
// Style.
//

const ProseContainer = tiwi.div`
  min-w-0
  w-full
  max-w-[68ch]
  mx-auto
  lg:mx-0
`

//
// Component.
//

export const RfdProse: FC<RfdProseProps> = props => {
  const { html } = props
  const navigate = useNavigate()

  const handleClick = (event: MouseEvent<HTMLDivElement>): void => {
    if (
      event.defaultPrevented ||
      event.button !== 0 ||
      event.metaKey ||
      event.ctrlKey ||
      event.shiftKey ||
      event.altKey
    ) {
      return
    }

    const target = event.target
    if (!(target instanceof Element)) {
      return
    }

    const anchor = target.closest('a[data-rfd-link]')
    if (!(anchor instanceof HTMLAnchorElement)) {
      return
    }

    const rawLink = anchor.getAttribute('data-rfd-link')
    if (rawLink === null) {
      return
    }

    const match = rawLink.match(/^\/rfds\/(D\d+)(#.*)?$/)
    if (!match) {
      return
    }

    event.preventDefault()
    const targetId = match[1]
    const hash = match[2] !== undefined ? match[2].slice(1) : undefined

    void navigate({
      to: '/rfds/$id',
      params: { id: targetId },
      hash,
    })
  }

  return (
    <ProseContainer
      data-rfd-prose=""
      onClick={handleClick}
      dangerouslySetInnerHTML={{ __html: html }}
    />
  )
}
