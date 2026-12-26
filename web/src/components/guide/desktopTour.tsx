import { useState } from 'react'
import type { FC } from 'react'
import { Dialog } from '@base-ui/react/dialog'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { SHOTS, type ShotId } from '../../shots/manifest'
import { ProductShot } from '../productShot'
import { GuideIcon } from './guideIcon'

//
// Constants.
//

// Percentages refer to the cropped window, excluding the capture's outer 24 pt.
const LANDMARKS = {
  preview: [
    { name: 'window', x: 4, y: 13 },
    { name: 'dimensions', x: 17, y: 13 },
    { name: 'image', x: 63, y: 53 },
    { name: 'zoom', x: 83, y: 13 },
    { name: 'fullscreen', x: 97, y: 13 },
  ],
  files: [
    { name: 'favorites', x: 16, y: 19 },
    { name: 'history', x: 11, y: -4 },
    { name: 'items', x: 40, y: 31 },
    { name: 'sort', x: 75, y: 10 },
    { name: 'search', x: 90, y: -4 },
  ],
} as const
const APPS = ['preview', 'files'] as const

//
// Style.
//

const Stage = tiwi.div`
  guide-stage
  guide-wallpaper
  relative
  isolate
  px-4
  pt-4
  pb-8
  sm:p-8
  sm:pb-14
`

const Tools = tiwi.div`
  mb-8
  flex
  items-center
  justify-between
  gap-3
  sm:mb-12
  sm:grid
  sm:grid-cols-[1fr_auto_1fr]
`

const Source = tiwi.span`
  guide-label
  hidden
  text-white
  sm:block
`

const Switcher = tiwi.div`
  guide-glass
  flex
  rounded-full
  p-1
`

const Tab = tiwi.button`
  guide-action
  min-h-10
  text-primary
  hover:bg-fill-1
  aria-pressed:guide-primary
`

const Enlarge = tiwi(Dialog.Trigger)`
  guide-glass
  grid
  size-11
  place-items-center
  justify-self-end
  rounded-full
  hover:bg-surface-1
`

const WindowFrame = tiwi.div`
  relative
  mx-auto
  w-full
  max-w-[880px]
  rounded-[1.8%/3%]
  shadow-window
  [container-type:inline-size]
`

const Crop = tiwi.div`
  overflow-hidden
  rounded-[inherit]
`

const Capture = tiwi.div`
  -m-[2.45cqi]

  ${{
    preview: `-m-[2.63cqi]`,
  }}
`

const Pin = tiwi.button`
  absolute
  grid
  size-9
  -translate-x-1/2
  -translate-y-1/2
  place-items-center
  rounded-full
  sm:size-11
  aria-pressed:z-10

  ${{
    stem: `
      before:absolute
      before:bottom-1/2
      before:h-[4.5cqi]
      before:w-px
      before:bg-white/85
      before:shadow-sm
    `,
    above: `
      before:top-1/2
      before:bottom-auto
      before:h-[3.5cqi]
    `,
  }}
`

const Marker = tiwi.span`
  guide-marker
  relative
  transition
  sm:size-8
  sm:text-base

  ${{
    selected: `
      scale-110
      bg-accent
      text-accent-ink
      ring-4
      ring-accent/30
    `,
  }}
`

const Key = tiwi.div`
  flex
  flex-col-reverse
  sm:flex-col
`

const Legend = tiwi.div`
  mt-5
  grid
  grid-cols-2
  gap-1
  sm:grid-cols-5
  sm:gap-2
`

const Landmark = tiwi.button`
  flex
  min-h-12
  items-center
  gap-3
  rounded-3xl
  p-2
  text-start
  sm:p-3
  text-sm
  font-semibold
  hover:bg-fill-1
  aria-pressed:bg-accent-tint
  sm:flex-col
  sm:items-start
  lg:flex-row
  lg:items-center
  lg:p-4
  lg:text-base
`

const Caption = tiwi.p`
  guide-muted
  mx-auto
  mt-5
  min-h-[6.5em]
  max-w-[55ch]
  text-pretty
  leading-relaxed
  sm:min-h-[4.9em]
  md:min-h-[3.3em]
  sm:text-center
  sm:text-lg
  sm:leading-relaxed
`

const Scrim = tiwi(Dialog.Backdrop)`
  fixed
  inset-0
  z-50
  bg-black/80
  backdrop-blur-md
`

const Lightbox = tiwi(Dialog.Popup)`
  fixed
  inset-0
  z-50
  flex
  flex-col
  items-center
  justify-center
  gap-4
  p-3
  outline-none
`

const ZoomBar = tiwi.div`
  flex
  w-full
  max-w-5xl
  items-center
  justify-between
  gap-3
  text-white
`

const ZoomTitle = tiwi(Dialog.Title)`
  me-auto
  font-semibold
`

const ZoomButton = tiwi.button`
  guide-action
  bg-white/15
  hover:bg-white/25
`

const Close = tiwi(Dialog.Close)`
  grid
  size-11
  place-items-center
  rounded-full
  bg-white/15
  hover:bg-white/25
`

const Canvas = tiwi.div`
  max-w-full
  overflow-auto
  rounded-xl
`

const Plate = tiwi.div`
  w-[min(94vw,128dvh,1420px)]
`

//
// Component.
//

export const DesktopTour: FC = () => {
  const t = useTranslations()
  const [app, setApp] = useState<ShotId>('preview')
  const [index, setIndex] = useState(0)
  const [isOpen, setIsOpen] = useState(false)
  const [isActual, setIsActual] = useState(false)
  const landmarks = LANDMARKS[app]
  const alt = t(`tour.${app}.alt`)

  return (
    <>
      <Stage>
        <Tools>
          <Source>{t('tour.source')}</Source>
          <Switcher role="group" aria-label={t('tour.switch')}>
            {APPS.map(id => (
              <Tab
                key={id}
                aria-pressed={app === id}
                onClick={() => {
                  setApp(id)
                  setIndex(0)
                }}
              >
                {t(`tour.${id}`)}
              </Tab>
            ))}
          </Switcher>
          <Dialog.Root
            open={isOpen}
            onOpenChange={nextOpen => {
              setIsOpen(nextOpen)
              setIsActual(false)
            }}
          >
            <Enlarge aria-label={t('tour.expand')} title={t('tour.expand')}>
              <GuideIcon name="expand" />
            </Enlarge>
            <Dialog.Portal>
              <Scrim />
              <Lightbox
                data-guide=""
                onClick={event => {
                  if (event.target === event.currentTarget) {
                    setIsOpen(false)
                  }
                }}
              >
                <ZoomBar>
                  <ZoomTitle>{t(`tour.${app}`)}</ZoomTitle>
                  <ZoomButton aria-pressed={isActual} onClick={() => setIsActual(!isActual)}>
                    {isActual ? t('tour.fit') : t('tour.actual')}
                  </ZoomButton>
                  <Close aria-label={t('tour.close')} title={t('tour.close')}>
                    <GuideIcon name="close" />
                  </Close>
                </ZoomBar>
                <Canvas role="region" aria-label={t(`tour.${app}`)} tabIndex={0}>
                  <Plate style={{ width: isActual ? SHOTS[app].pixelWidth : undefined }}>
                    <ProductShot shotId={app} alt={alt} isFramed={false} isPriority />
                  </Plate>
                </Canvas>
              </Lightbox>
            </Dialog.Portal>
          </Dialog.Root>
        </Tools>
        <WindowFrame dir="ltr">
          <Crop>
            <Capture key={app} $preview={app === 'preview'}>
              <ProductShot shotId={app} alt={alt} isFramed={false} isPriority />
            </Capture>
          </Crop>
          {landmarks.map(({ name, x, y }, i) => (
            <Pin
              key={name}
              $stem={y < 0 || (app === 'preview' && name !== 'image')}
              $above={y < 0}
              title={t(`tour.${name}`)}
              style={{ insetInlineStart: `${x}%`, top: `${y}%` }}
              aria-label={t('tour.pin', { number: i + 1, name: t(`tour.${name}`) })}
              aria-pressed={index === i}
              onMouseEnter={() => setIndex(i)}
              onFocus={() => setIndex(i)}
              onClick={() => setIndex(i)}
            >
              <Marker $selected={index === i}>{i + 1}</Marker>
            </Pin>
          ))}
        </WindowFrame>
      </Stage>
      <Key>
        <Legend role="group" aria-label={t('tour.legend')}>
          {landmarks.map(({ name }, i) => (
            <Landmark
              key={name}
              aria-pressed={index === i}
              onMouseEnter={() => setIndex(i)}
              onFocus={() => setIndex(i)}
              onClick={() => setIndex(i)}
            >
              <Marker $selected={index === i}>{i + 1}</Marker>
              {t(`tour.${name}`)}
            </Landmark>
          ))}
        </Legend>
        <Caption role="status">{t(`tour.${landmarks[index].name}.detail`)}</Caption>
      </Key>
    </>
  )
}
