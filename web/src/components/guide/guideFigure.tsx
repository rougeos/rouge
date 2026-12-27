import type { FC } from 'react'
import { useState } from 'react'
import { Button } from '@base-ui/react/button'
import { Dialog } from '@base-ui/react/dialog'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { ProductShot } from '../productShot'
import { DesktopDiagram } from './desktopDiagram'
import { PrintedDiagram } from './printedDiagram'

//
// Constants.
//

const FIGURES = {
  desktop: ['1.1', 'guide.desktop.caption'],
  files: ['2.1', 'guide.files.caption'],
  preview: ['2.2', 'guide.peek.caption'],
  folders: ['3.1', 'guide.home.caption'],
  versions: ['5.1', 'guide.updates.caption'],
} as const

const LANDMARKS = [
  ['guide.desktop.bar', 48, 14],
  ['guide.desktop.menus', 12, 15],
  ['guide.desktop.status', 90, 15],
  ['guide.desktop.windows', 74, 47],
  ['guide.desktop.dock', 61, 84],
  ['guide.places.launcher', 34, 84],
] as const

//
// Props.
//

interface GuideFigureProps {
  readonly id: keyof typeof FIGURES
}

//
// Style.
//

const Plate = tiwi.div`
  relative
  isolate
  [container-type:inline-size]
`

const Caption = tiwi.figcaption`
  mt-2
  flex
  items-start
  gap-2
  text-[length:var(--small)]
  leading-snug
  text-secondary
  ${{
    floating: 'mt-4',
  }}
`

const Label = tiwi.strong`
  me-1.5
  font-semibold
  text-primary
`

const Expand = tiwi.svg`
  ms-auto
  size-4
  shrink-0
`

const Zoom = tiwi(Dialog.Trigger)`
  absolute
  inset-x-0
  top-0
  -bottom-7
  w-full
  cursor-zoom-in!
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const Marker = tiwi(Button)`
  absolute
  z-10
  grid
  size-[clamp(1.65rem,7cqi,3.5rem)]
  -translate-1/2
  place-items-center
  cursor-pointer
  [--pin-size:clamp(1.18rem,5.1cqi,2.35rem)]
  [font-size:clamp(.7rem,2.65cqi,1.25rem)]
  before:absolute
  before:bottom-1/2
  before:h-[5cqi]
  before:w-px
  before:bg-black/60
  before:shadow-[1px_0_0_#ffffff90]
  ${{
    window: 'before:hidden',
    dock: `
      before:top-1/2
      before:h-[5cqi]
    `,
  }}
`

const Index = tiwi.span`
  relative
  grid
  size-[var(--pin-size,1.35rem)]
  shrink-0
  place-items-center
  rounded-full
  border
  border-line-3
  font-mono
  leading-none
  font-medium
  ${{
    onImage: `
      bg-white
      text-[color:var(--color-accent-ink)]
      shadow-sm
    `,
    active: `
      border-transparent
      bg-[#efb853]
      text-[color:var(--color-accent-ink)]
    `,
  }}
`

const Legend = tiwi.div`
  mt-[5cqi]
  grid
  grid-flow-col
  grid-rows-3
  grid-cols-[1.4fr_1fr]
  gap-x-2
  gap-y-1
  text-[length:var(--small)]
  leading-tight
  max-[480px]:grid-flow-row
  max-[480px]:grid-cols-1
  max-[480px]:grid-rows-none
`

const Landmark = tiwi(Button)`
  flex
  min-h-9
  items-center
  gap-2
  text-start
  ${{
    selected: 'font-semibold',
  }}
`

const Hint = tiwi.p`
  mt-[2.5cqi]
  text-[length:var(--small)]
  text-secondary
`

const Veil = tiwi(Dialog.Backdrop)`
  fixed
  inset-0
  z-50
  bg-black/75
`

const Lightbox = tiwi(Dialog.Popup)`
  fixed
  inset-0
  z-50
  m-auto
  flex
  h-fit
  max-h-[95dvh]
  w-[min(94vw,122dvh)]
  flex-col
  bg-[light-dark(#fcfbf9,#1a1a1d)]
  text-primary
  shadow-dialog
`

const Bar = tiwi.div`
  flex
  shrink-0
  items-center
  gap-4
  px-4
  py-1
  text-xs
`

const Title = tiwi(Dialog.Title)`
  me-auto
  font-medium
`

const Scale = tiwi(Button)`
  min-h-11
  cursor-pointer
  underline-offset-4
  hover:underline
`

const Close = tiwi(Dialog.Close)`
  grid
  size-11
  cursor-pointer
  place-items-center
  hover:bg-fill-1
`

const Viewport = tiwi.div`
  overflow-auto
  overscroll-contain
`

const Enlarged = tiwi.div`
  relative
  [--foil:light-dark(#b2781d,#e8b660)]
  w-full
  [container-type:inline-size]
  ${{
    full: 'min-w-[max(140%,65rem)]',
    floating: 'p-6',
  }}
`

//
// Component.
//

export const GuideFigure: FC<GuideFigureProps> = props => {
  const { id } = props
  const t = useTranslations()
  const [isFullSize, setIsFullSize] = useState(false)
  const [selected, setSelected] = useState<number>()
  const [hovered, setHovered] = useState<number>()
  const active = hovered ?? selected
  const [number, caption] = FIGURES[id]
  const figure = t('guide.figure', { number })
  const isDesktop = id === 'desktop'
  const isFloatingShot = id === 'files' || id === 'preview'

  const renderPlate = () => {
    if (isDesktop) {
      return <DesktopDiagram />
    }
    if (id === 'files' || id === 'preview') {
      return (
        <ProductShot
          shotId={id}
          alt={t(id === 'files' ? 'guide.files.alt' : 'guide.peek.alt')}
          isFramed={false}
          isPriority
        />
      )
    }
    return <PrintedDiagram kind={id} />
  }

  const renderMarkers = () => isDesktop && LANDMARKS.map(([label, x, y], index) => (
    <Marker
      key={label}
      $window={index === 3}
      $dock={index >= 4}
      style={{ insetInlineStart: `${x}%`, top: `${y}%` }}
      aria-label={t(label)}
      title={t(label)}
      aria-pressed={selected === index}
      onPointerEnter={() => setHovered(index)}
      onPointerLeave={() => setHovered(undefined)}
      onClick={() => setSelected(index)}
    >
      <Index $onImage $active={active === index}>{index + 1}</Index>
    </Marker>
  ))

  return (
    <>
      <figure>
        <Dialog.Root onOpenChange={() => setIsFullSize(false)}>
          <Plate dir={isDesktop ? 'ltr' : undefined}>
            {renderPlate()}
            <Zoom aria-label={t('guide.enlarge', { figure })} />
            {renderMarkers()}
          </Plate>
          <Dialog.Portal>
            <Veil />
            <Lightbox>
              <Bar>
                <Title>{figure}</Title>
                <Scale onClick={() => setIsFullSize(value => !value)}>
                  {t(isFullSize ? 'guide.fit' : 'guide.fullSize')}
                </Scale>
                <Close aria-label={t('guide.dismiss')}>
                  <svg width="18" height="18" viewBox="0 0 18 18" stroke="currentColor" strokeWidth="1.5" aria-hidden="true">
                    <path d="m3 3 12 12M3 15 15 3" />
                  </svg>
                </Close>
              </Bar>
              <Viewport>
                <Enlarged $full={isFullSize} $floating={isFloatingShot} dir={isDesktop ? 'ltr' : undefined}>
                  {renderPlate()}
                  {renderMarkers()}
                </Enlarged>
              </Viewport>
            </Lightbox>
          </Dialog.Portal>
        </Dialog.Root>
        <Caption $floating={isFloatingShot}>
          <span><Label>{figure}</Label>{t(caption)}</span>
          <Expand viewBox="0 0 16 16" fill="none" stroke="currentColor" aria-hidden="true">
            <path d="M9 2h5v5m0-5L9 7M7 14H2V9m0 5 5-5" />
          </Expand>
        </Caption>
      </figure>
      {isDesktop && (
        <>
          <Legend>
            {LANDMARKS.map(([label], index) => (
              <Landmark
                key={label}
                $selected={active === index}
                aria-pressed={selected === index}
                onPointerEnter={() => setHovered(index)}
                onPointerLeave={() => setHovered(undefined)}
                onClick={() => setSelected(index)}
              >
                <Index $active={active === index}>{index + 1}</Index>
                {t(label)}
              </Landmark>
            ))}
          </Legend>
          <Hint>{t('guide.desktop.hint')}</Hint>
        </>
      )}
    </>
  )
}
