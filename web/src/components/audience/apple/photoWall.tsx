import { useEffect, useRef, useState, type FC, type PointerEvent } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { RewindTrack } from '../rewindTrack'

//
// Constants.
//

const YEARS = Array.from({ length: 13 }, (_, i) => String(2026 - i))
const FRAMES = Array.from({ length: 78 }, (_, index) => index % 42)

//
// Types.
//

interface Sample {
  readonly x: number
  readonly time: number
}

//
// Style.
//

const Wall = tiwi.div`
  av-wall
`

const Frames = tiwi.div`
  av-frames
`

const Image = tiwi.img`
  av-frame
`

const Arrival = tiwi.p`
  av-arrival
`

//
// Component.
//

export const PhotoWall: FC = () => {
  const t = useTranslations()
  const wall = useRef<HTMLDivElement>(null)
  const frame = useRef(0)
  const samples = useRef<Sample[]>([])
  const [index, setIndex] = useState(0)
  const [hasArrived, setArrived] = useState(false)
  const stop = () => cancelAnimationFrame(frame.current)

  useEffect(() => {
    const element = wall.current
    if (!element) {
      return
    }
    const update = () => {
      const end = element.scrollWidth - element.clientWidth
      const progress = Math.min(1, Math.max(0, element.scrollLeft / end))
      const year = Math.round(progress * (YEARS.length - 1))
      // Track fractional scroll positions without rerendering every photograph on every frame.
      const offset = progress - year / (YEARS.length - 1)
      element.parentElement?.style.setProperty('--av-scroll-offset', `${offset * 100}%`)
      setIndex(year)
      setArrived(element.scrollLeft >= end - 1)
    }
    const resize = new ResizeObserver(update)
    resize.observe(element)
    element.addEventListener('scroll', update)
    element.addEventListener('wheel', stop, { passive: true })
    return () => {
      stop()
      resize.disconnect()
      element.removeEventListener('scroll', update)
      element.removeEventListener('wheel', stop)
    }
  }, [])

  // Leave wheel and touch to the native scroller. Only a mouse needs momentum.
  const release = (event: PointerEvent<HTMLDivElement>) => {
    const element = event.currentTarget
    const first = samples.current.find(point => event.timeStamp - point.time <= 80)
    samples.current = []
    if (!first || matchMedia('(prefers-reduced-motion: reduce)').matches) {
      return
    }
    let velocity = (first.x - event.clientX) / Math.max(1, event.timeStamp - first.time)
    let last = performance.now()
    let position = element.scrollLeft
    const glide = (now: number) => {
      const dt = Math.max(0, now - last)
      last = now
      velocity *= Math.exp(-dt / 325)
      position += velocity * dt
      element.scrollLeft = position
      if (Math.abs(velocity) >= .02 && position > 0 && position < element.scrollWidth - element.clientWidth) {
        frame.current = requestAnimationFrame(glide)
      }
    }
    frame.current = requestAnimationFrame(glide)
  }

  return (
    <>
      <Wall ref={wall} dir="ltr" tabIndex={-1}
        onPointerDown={event => {
          stop()
          if (event.pointerType === 'mouse' && event.button === 0) {
            event.currentTarget.setPointerCapture(event.pointerId)
            samples.current = [{ x: event.clientX, time: event.timeStamp }]
          }
        }}
        onPointerMove={event => {
          const previous = samples.current.at(-1)
          if (previous) {
            event.currentTarget.scrollLeft += previous.x - event.clientX
            samples.current.push({ x: event.clientX, time: event.timeStamp })
            samples.current = samples.current.filter(point => event.timeStamp - point.time <= 80)
          }
        }}
        onPointerCancel={() => { samples.current = [] }}
        onPointerUp={release}
      >
        <Frames>
          {FRAMES.map((n, i) => (
            <Image key={i} src={`/audience/${n}.webp`} alt="" draggable={false} loading="lazy" />
          ))}
          <Image data-arrival src="/audience/2014.webp" alt={t('apple.arrived')} draggable={false} loading="lazy" />
        </Frames>
      </Wall>
      <RewindTrack label={t('apple.year')} stops={YEARS} index={index} isYear
        onIndexChange={i => {
          stop()
          const element = wall.current
          if (element) {
            element.scrollLeft = i / (YEARS.length - 1) * (element.scrollWidth - element.clientWidth)
          }
        }}
      />
      <Arrival aria-live="polite">{t(hasArrived ? 'apple.arrived' : 'apple.flick')}</Arrival>
    </>
  )
}
