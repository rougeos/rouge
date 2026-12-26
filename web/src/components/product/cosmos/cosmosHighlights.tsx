import { useRef, useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { BRAND } from '../../../brand'
import { useLocale } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import { SPACES } from './browserPreview'
import { WindowStudy } from './windowStudy'

//
// Constants.
//

const SLIDES = ['layout', 'spaces', 'engine', 'native'] as const
const WINDOWS = [
  { platform: 'mac', page: 'code' },
  { platform: 'os', page: 'mountain' },
  { platform: 'windows', page: 'prism' },
] as const

//
// Style.
//

const Band = tiwi.section`
  bg-(--gallery)
  py-16
  sm:py-24
  lg:py-28
`

const Inner = tiwi.div`
  product-width
`

const Heading = tiwi.h2`
  product-display
  mb-8
  sm:mb-12
`

const Stage = tiwi.div`
  product-stage
  touch-pan-y
  touch-pinch-zoom
  aspect-[4/5]
  sm:aspect-[1.55]
  lg:aspect-[1.85]
`

const Slide = tiwi.div`
  absolute
  inset-0
  flex
  flex-col
  items-center
  pt-[clamp(2rem,5cqw,4rem)]
  text-center
  text-[#12152c]
  ${{
    direction: {
      next: `cosmos-slide-forward`,
      previous: `cosmos-slide-back`,
    },
    slide: {
      layout: `cosmos-aurora`,
      spaces: `cosmos-sunrise`,
      engine: `
        cosmos-glass
        bg-cover
        bg-center
        text-white
      `,
      native: `
        bg-[linear-gradient(160deg,#050824_20%,#294dee_75%,#97e5ff)]
        text-white
      `,
    },
  }}
`

const Title = tiwi.h3`
  max-w-[90%]
  text-[clamp(1.65rem,3.7cqw,2.65rem)]
  leading-[1.06]
  font-semibold
  tracking-[-0.04em]
  text-balance
`

const Lead = tiwi.p`
  mt-3
  max-w-[min(87%,32rem)]
  text-[clamp(15px,1.85cqw,21px)]
  leading-snug
  font-medium
  tracking-tight
  text-balance
  opacity-80
`

const Scene = tiwi.div`
  relative
  mt-6
  w-full
  flex-1
  text-start
  text-[1cqw]
  text-primary
  sm:mt-9
`

const Behind = tiwi.div`
  absolute
  start-[6%]
  top-0
  aspect-[1.34]
  w-[78%]
  sm:w-[54%]
`

const Front = tiwi.div`
  absolute
  start-[23%]
  top-[31%]
  aspect-[1.52]
  w-[88%]
  sm:start-[42%]
  sm:top-[14%]
  sm:w-[53%]
`

const Trio = tiwi.div`
  flex
  h-full
  items-center
  justify-center
  gap-[4cqw]
  pb-[5cqw]
  text-[#321a23]
`

const Space = tiwi.div`
  flex
  flex-col
  items-center
  gap-[3cqw]
  text-[clamp(12px,2.3cqw,26px)]
  font-semibold
  tracking-tight
  first:rotate-[-9deg]
  first:translate-y-[3cqw]
  last:rotate-[9deg]
  last:translate-y-[3cqw]
`

const Icon = tiwi.div`
  grid
  size-[23cqw]
  place-items-center
  rounded-[28%]
  text-white
  shadow-[inset_0_2px_3px_#ffffffcc,inset_0_-6px_10px_#27002d66,0_4px_0_#380b5840,0_2cqw_3cqw_-0.5cqw_#6e221d77]
  sm:size-[16cqw]
  [&_svg]:size-[48%]
  [&_svg]:drop-shadow-md
  ${{
    space: {
      work: `bg-linear-to-br from-[#62d4ff] via-[#3264ff] to-[#121186]`,
      research: `bg-linear-to-br from-[#ffc5fc] via-[#b348f1] to-[#4b147d]`,
      personal: `bg-linear-to-br from-[#ffed83] via-[#ff7524] to-[#c51c41]`,
    },
  }}
`

const Toolbar = tiwi.div`
  cosmos-window
  absolute
  start-[8%]
  top-[25%]
  flex
  w-[100%]
  items-center
  gap-[3cqw]
  rounded-[3cqw]
  p-[3cqw]
  text-[2.35cqw]
  [&_svg]:size-[1.25em]
`

const Field = tiwi.div`
  flex
  flex-1
  items-center
  justify-center
  gap-[1.6cqw]
  rounded-[1.8cqw]
  bg-surface-1
  py-[2cqw]
  shadow-sm
`

const Platform = tiwi.div`
  absolute
  top-[15%]
  aspect-[1.32]
  w-[58%]
  first:start-[-10%]
  last:end-[-10%]
  first:[&>p]:text-start
  first:[&>p]:ps-[12cqw]
  last:[&>p]:text-end
  last:[&>p]:pe-[12cqw]
  sm:w-[45%]
  sm:first:start-[3%]
  sm:last:end-[3%]
  sm:first:[&>p]:ps-[6cqw]
  sm:last:[&>p]:pe-[6cqw]
  ${{
    center: `
      start-[20%]
      top-0
      z-10
      w-[60%]
      sm:start-[24%]
      sm:w-[52%]
    `,
  }}
`

const PlatformName = tiwi.p`
  mb-3
  text-center
  text-[clamp(12px,1.5cqw,18px)]
  font-medium
  text-white
`

const Controls = tiwi.div`
  mt-6
  flex
  items-center
  justify-center
  gap-3
`

const Arrow = tiwi(Button)`
  grid
  size-11
  place-items-center
  rounded-full
  bg-fill-2
  hover:bg-fill-3
  active:bg-fill-4
`

const Dots = tiwi.div`
  flex
  rounded-full
  bg-fill-2
  px-3
`

const Dot = tiwi(Button)`
  grid
  h-11
  min-w-8
  place-items-center
  rounded-full
  px-2.5
  after:h-2
  after:w-2
  after:rounded-full
  after:bg-inverse/40
  after:transition-[width,background-color]
  after:duration-(--motion-resize)
  hover:after:bg-inverse
  aria-pressed:after:w-8
  aria-pressed:after:bg-inverse
`

//
// Component.
//

export const CosmosHighlights: FC = () => {
  const { t, dir } = useLocale()
  const start = useRef<number | undefined>(undefined)
  const [{ index, direction }, setPosition] = useState<{
    readonly index: number
    readonly direction?: 'previous' | 'next'
  }>({ index: 0 })
  const slide = SLIDES[index]
  const move = (step: number) => {
    if (step !== 0) {
      setPosition({
        index: (index + step + SLIDES.length) % SLIDES.length,
        direction: step > 0 ? 'next' : 'previous',
      })
    }
  }

  return (
    <Band id="highlights" aria-labelledby="highlight-title">
      <Inner>
        <Heading id="highlight-title">{t('cosmos.highlights')}</Heading>
        <Stage
          aria-live="polite"
          aria-atomic="true"
          onPointerDown={event => {
            if (event.isPrimary && event.pointerType === 'touch') {
              start.current = event.clientX
            }
          }}
          onPointerCancel={() => { start.current = undefined }}
          onPointerUp={event => {
            if (start.current === undefined || !event.isPrimary) {
              return
            }
            const distance = (start.current - event.clientX) * (dir === 'rtl' ? -1 : 1)
            start.current = undefined
            if (Math.abs(distance) > 48) {
              move(Math.sign(distance))
            }
          }}
        >
          <Slide key={slide} $slide={slide} $direction={direction}>
            <Title>{t(`cosmos.${slide}.title`)}</Title>
            <Lead>{t(`cosmos.${slide}.body`, { brand: BRAND.name })}</Lead>
            <Scene aria-hidden="true">
              {slide === 'layout' && (
                <>
                  <Behind><WindowStudy page="mountain" layout="sidebar" /></Behind>
                  <Front><WindowStudy page="prism" layout="top" /></Front>
                </>
              )}
              {slide === 'spaces' && (
                <Trio>
                  {SPACES.map(space => (
                    <Space key={space}>
                      <Icon $space={space}><ProductGlyph name={space} /></Icon>
                      {t(`cosmos.${space}`)}
                    </Space>
                  ))}
                </Trio>
              )}
              {slide === 'engine' && (
                <Toolbar>
                  <ProductGlyph name="sidebar" />
                  <ProductGlyph name="back" />
                  <ProductGlyph name="next" />
                  <Field>
                    <ProductGlyph name="lock" />
                    {t('cosmos.prism.url')}
                  </Field>
                  <ProductGlyph name="split" />
                </Toolbar>
              )}
              {slide === 'native' && WINDOWS.map(({ platform, page }) => (
                <Platform key={platform} $center={platform === 'os'}>
                  <PlatformName>{t(`product.${platform}`, { brand: BRAND.name })}</PlatformName>
                  <WindowStudy page={page} layout="compact" />
                </Platform>
              ))}
            </Scene>
          </Slide>
        </Stage>
        <Controls>
          <Arrow aria-label={t('product.previous')} onClick={() => move(-1)}>
            <ProductGlyph name="back" />
          </Arrow>
          <Dots>
            {SLIDES.map((id, position) => (
              <Dot
                key={id}
                aria-label={t(`cosmos.${id}.title`)}
                aria-pressed={slide === id}
                onClick={() => move(position - index)}
              />
            ))}
          </Dots>
          <Arrow aria-label={t('product.next')} onClick={() => move(1)}>
            <ProductGlyph name="next" />
          </Arrow>
        </Controls>
      </Inner>
    </Band>
  )
}
