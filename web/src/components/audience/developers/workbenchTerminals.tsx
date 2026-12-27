import { useEffect, useRef, useState, type FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { SceneWindow } from '../sceneWindow'

//
// Style.
//

const Pair = tiwi.div`
  av-terminals
`

const Console = tiwi.div`
  av-console
`

const Cursor = tiwi.span`
  av-cursor
`

const Transcript = tiwi.span`
  sr-only
`

const Caption = tiwi.figcaption`
  av-caption
`

//
// Component.
//

export const WorkbenchTerminals: FC = () => {
  const t = useTranslations()
  const pair = useRef<HTMLDivElement>(null)
  const [elapsed, setElapsed] = useState(Infinity)
  const first = t('dev.install')
  const second = t('dev.version')
  const installed = first.length * 28 + 300
  const start = installed + 500
  const end = start + second.length * 28 + 240

  useEffect(() => {
    const media = matchMedia('(prefers-reduced-motion: reduce)')
    const bounds = pair.current?.getBoundingClientRect()
    if (!bounds || media.matches || bounds.top >= innerHeight || bounds.bottom <= 0) {
      return
    }

    const since = performance.now()
    const controller = new AbortController()
    const finish = () => {
      controller.abort()
      clearInterval(timer)
      setElapsed(Infinity)
    }
    setElapsed(0)
    const timer = window.setInterval(() => {
      const time = performance.now() - since
      if (time >= end) {
        finish()
      } else {
        setElapsed(time)
      }
    }, 28)
    const options = { passive: true, signal: controller.signal }
    for (const event of ['keydown', 'pointerdown', 'scroll', 'wheel', 'touchstart']) {
      window.addEventListener(event, finish, options)
    }
    media.addEventListener('change', finish, options)
    return () => {
      controller.abort()
      clearInterval(timer)
    }
  }, [end])

  return (
    <figure>
      <Pair ref={pair} dir="ltr">
        {(['dev.atlas', 'dev.client'] as const).map((key, index) => {
          const name = t(key)
          const command = index ? second : first
          const answer = t(index ? 'dev.missing' : 'dev.installed')
          const count = Math.max(0, Math.floor((elapsed - (index ? start : 0)) / 28))
          return (
            <SceneWindow key={key} title={name} subtitle={t('dev.workbench')} label={t('dev.terminal', { name })}>
              <Transcript>{command}<br />{answer}</Transcript>
              <Console aria-hidden="true">
                {command.slice(0, count)}
                {elapsed >= (index ? end : installed) ? <div>{answer}</div> : undefined}
                {index === 1 && elapsed >= end ? <div>$ <Cursor /></div> : undefined}
              </Console>
            </SceneWindow>
          )
        })}
      </Pair>
      <Caption>{t('dev.caption')}</Caption>
    </figure>
  )
}
