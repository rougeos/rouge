import { useRef, useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useLocale } from '../../i18n'
import { ProductShot } from '../productShot'
import { HomeIcon } from './homeIcon'
import { HomeSection } from './homeSection'
import { RidgePhoto } from './ridgePhoto'

//
// Constants.
//

const STORIES = ['resume', 'privacy', 'undo', 'update'] as const

//
// Props.
//

interface HomeHighlightsProps {
  readonly title: string
}

//
// Style.
//

const Reel = tiwi.div`
  mx-[calc(50%-50vw)]
  flex
  snap-x
  snap-mandatory
  gap-3
  overflow-x-auto
  overscroll-x-contain
  px-[max(6vw,calc((100vw-1168px)/2))]
  [scrollbar-width:none]
  focus-visible:outline-2
  focus-visible:outline-focus-ring
  motion-safe:scroll-smooth
  sm:gap-5
`

const Slide = tiwi.article`
  flex
  w-full
  shrink-0
  snap-center
  flex-col
  items-center
  overflow-hidden
  rounded-[28px]
  px-5
  pt-[clamp(2rem,4vw,4rem)]
  text-center
  text-primary
  sm:px-10

  ${{
    scene: {
      resume: `
        [background-image:linear-gradient(light-dark(#f1f6ff,#161932ab),light-dark(#eef4ffde,#16193288)_30%,transparent_65%),url(/home/lake.svg)]
        bg-cover
        bg-center
      `,
      privacy: `
        [background:radial-gradient(ellipse_at_50%_110%,light-dark(#8fa3b9,#223749),light-dark(#f4f9ff,#090b10)_75%)]
      `,
      undo: `
        [background:linear-gradient(155deg,light-dark(#fff9ed,#251420),light-dark(#ffdeb3,#693124)_55%,light-dark(#ff9740,#ca6527))]
      `,
      update: `
        [background:radial-gradient(ellipse_at_50%_85%,light-dark(#8bc1ff,#234d93),light-dark(#e5f5ff,#0a1526)_74%)]
      `,
    },
  }}
`

const Headline = tiwi.h3`
  max-w-[800px]
  text-[clamp(26px,3vw,44px)]
  font-semibold
  leading-[1.08]
  tracking-[-0.035em]
  text-balance
`

const Story = tiwi.p`
  mt-3
  max-w-[620px]
  text-[clamp(16px,1.5vw,20px)]
  leading-snug
  font-medium
  tracking-[-0.012em]
  text-balance
`

const Art = tiwi.div`
  relative
  mx-auto
  my-auto
  flex
  h-[clamp(310px,32vw,440px)]
  w-full
  max-w-[min(850px,72vw)]
  max-sm:max-w-full
  flex-col
  items-center
  justify-center
`

const Photo = tiwi.div`
  absolute
  start-[2%]
  top-[3%]
  w-[min(84%,300px)]
  sm:top-[13%]
  overflow-hidden
  rounded-xl
  shadow-window
  [&_figure]:-m-[2.63%]
  sm:w-[57%]
`

const Mail = tiwi.div`
  relative
  ms-auto
  mt-32
  w-[90%]
  sm:mt-[14%]
  rounded-window
  bg-surface-1
  p-[clamp(1rem,2.5vw,2.25rem)]
  text-start
  text-primary
  shadow-floating
  sm:w-[55%]
`

const Subject = tiwi.div`
  mb-4
  flex
  items-center
  justify-between
  gap-2
  border-b
  border-line-1
  pb-4
  text-[clamp(14px,1.5vw,20px)]
  font-semibold
`

const Draft = tiwi.span`
  text-xs
  font-medium
  text-secondary
`

const Message = tiwi.p`
  text-[clamp(15px,1.5vw,21px)]
  leading-snug
  tracking-[-0.015em]
  after:ms-0.5
  after:border-s-2
  after:border-accent
`

const Lens = tiwi.div`
  grid
  w-[clamp(170px,18vw,255px)]
  aspect-square
  place-items-center
  rounded-full
  p-[3px]
  [background:conic-gradient(#acbbc5,#292e36,#060a13,#65778a,#10161b,#333943,#acbbc5)]
  shadow-[0_30px_55px_#000c,0_0_0_20px_#ffffff03,0_0_0_21px_#ffffff08,0_0_0_55px_#ffffff03,0_0_0_56px_#ffffff08]
`

const Iris = tiwi.div`
  size-full
  rounded-full
  [background:radial-gradient(circle_at_45%_46%,#fff9,transparent_3%),radial-gradient(ellipse_at_57%_65%,#367bdd,transparent_9%),radial-gradient(ellipse_at_46%_29%,#52efcfaa,transparent_18%),radial-gradient(circle,#000510_14%,#122556_18%,#020816_24%,#214443_28%,#0b1929_37%,#11151c_40%,#020915_44%,#364466_46%,#080b11_47%,#1c212b_59%,#000_60%)]
  shadow-[inset_0_4px_12px_#000,inset_0_-10px_20px_#626e81]
`

const Notice = tiwi.div`
  z-10
  inline-flex
  items-center
  gap-2
  rounded-full
  bg-surface-1
  px-5
  py-3.5
  text-[clamp(13px,1.4vw,18px)]
  leading-none
  font-semibold
  shadow-floating
  sm:gap-3
`

const Signals = tiwi(Notice)`
  -mt-4
  max-sm:gap-1.5
  max-sm:px-3
  bg-surface-2
`

const Light = tiwi.span`
  size-2.5
  rounded-full
  bg-green-400
  shadow-[0_0_14px_#36f97d99]

  ${{
    amber: `
      ms-2
      bg-orange-400
      shadow-[0_0_14px_#ff821199]
    `,
  }}
`

const Print = tiwi.div`
  relative
  mb-[-2%]
  w-[min(80%,320px)]
  -rotate-6
  rounded-lg
  bg-white
  p-2
  shadow-floating
  before:absolute
  before:inset-0
  before:-z-10
  before:rotate-12
  before:rounded-lg
  before:bg-white
  before:shadow-lg
  sm:w-[44%]
  sm:p-3
`

const Download = tiwi.svg`
  mb-7
  w-[clamp(150px,16vw,220px)]
  fill-none
  stroke-white
  drop-shadow-[0_10px_16px_#1451df44]
`

const Controls = tiwi.div`
  mt-6
  flex
  items-center
  justify-center
  gap-3
`

const Control = tiwi(Button)`
  grid
  size-11
  place-items-center
  rounded-full
  bg-fill-2
  text-xl
  text-primary
  hover:bg-fill-3
  focus-visible:ring-2
  focus-visible:ring-focus-ring
  disabled:opacity-disabled
  rtl:-scale-x-100

  ${{
    previous: `
      -scale-x-100
      rtl:scale-x-100
    `,
  }}
`

const Pagination = tiwi.div`
  flex
  items-center
  rounded-full
  bg-fill-2
  px-2
`

const Page = tiwi(Button)`
  grid
  h-11
  min-w-8
  place-items-center
  rounded-full
  px-2
  focus-visible:ring-2
  focus-visible:ring-focus-ring
  after:h-2
  after:w-2
  after:rounded-full
  after:bg-line-3
  hover:after:bg-inverse
  aria-pressed:after:w-8
  aria-pressed:after:bg-inverse
  motion-safe:after:transition-[width]
  motion-safe:after:duration-(--motion-state)
`

//
// Component.
//

export const HomeHighlights: FC<HomeHighlightsProps> = props => {
  const { title } = props
  const { t, dir } = useLocale()
  const [current, setCurrent] = useState(0)
  const reel = useRef<HTMLDivElement>(null)

  const goTo = (index: number) => {
    const track = reel.current
    if (track) {
      const left = track.children[index].getBoundingClientRect().left - track.children[0].getBoundingClientRect().left
      track.scrollTo({ left })
    }
  }

  return (
    <HomeSection title={title} isTinted>
      <Reel
        ref={reel}
        aria-live="polite"
        role="group"
        aria-label={title}
        tabIndex={0}
        onScroll={event => {
          const track = event.currentTarget
          const step = Math.abs(track.children[1].getBoundingClientRect().x - track.children[0].getBoundingClientRect().x)
          setCurrent(Math.min(STORIES.length - 1, Math.round(Math.abs(track.scrollLeft) / step)))
        }}
        onKeyDown={event => {
          if (event.key === 'ArrowRight' || event.key === 'ArrowLeft') {
            event.preventDefault()
            const isForward = (event.key === 'ArrowRight') === (dir === 'ltr')
            goTo(Math.min(STORIES.length - 1, Math.max(0, current + (isForward ? 1 : -1))))
          }
        }}
      >
        {STORIES.map(scene => (
          <Slide key={scene} $scene={scene} aria-hidden={scene !== STORIES[current]}>
            <Headline>{t(`home.highlights.${scene}.title`)}</Headline>
            <Story>{t(`home.highlights.${scene}.story`)}</Story>
            <Art aria-hidden="true">
              {scene === 'resume' && (
                <>
                  <Photo><ProductShot shotId="preview" alt="" isFramed={false} /></Photo>
                  <Mail>
                    <Subject>
                      {t('home.highlights.resume.subject')}
                      <Draft>{t('home.highlights.resume.draft')}</Draft>
                    </Subject>
                    <Message>{t('home.highlights.resume.body')}</Message>
                  </Mail>
                </>
              )}
              {scene === 'privacy' && (
                <>
                  <Lens><Iris /></Lens>
                  <Signals>
                    <Light /><HomeIcon name="camera" />{t('home.highlights.privacy.camera')}
                    <Light $amber /><HomeIcon name="mic" />{t('home.highlights.privacy.mic')}
                  </Signals>
                </>
              )}
              {scene === 'undo' && (
                <>
                  <Print><RidgePhoto alt="" /></Print>
                  <Notice><HomeIcon name="history" />{t('home.undo.earlier')}</Notice>
                </>
              )}
              {scene === 'update' && (
                <>
                  <Download viewBox="0 0 200 200" strokeWidth="8" strokeLinecap="round" strokeLinejoin="round">
                    <circle cx="100" cy="100" r="94" />
                    <circle cx="100" cy="100" r="82" fill="#2668db" stroke="none" />
                    <path d="M100 50V145 M62 109L100 147L138 109" />
                  </Download>
                  <Notice><HomeIcon name="check" />{t('home.highlights.update.ready')}</Notice>
                </>
              )}
            </Art>
          </Slide>
        ))}
      </Reel>
      <Controls>
        <Control
          $previous
          aria-label={t('home.highlights.previous')}
          title={t('home.highlights.previous')}
          disabled={current === 0}
          onClick={() => goTo(current - 1)}
        >
          <HomeIcon name="next" />
        </Control>
        <Pagination>
          {STORIES.map((story, index) => (
            <Page
              key={story}
              title={t(`home.highlights.${story}.title`)}
              aria-label={t(`home.highlights.${story}.title`)}
              aria-pressed={current === index}
              onClick={() => goTo(index)}
            />
          ))}
        </Pagination>
        <Control
          aria-label={t('home.highlights.next')}
          title={t('home.highlights.next')}
          disabled={current === STORIES.length - 1}
          onClick={() => goTo(current + 1)}
        >
          <HomeIcon name="next" />
        </Control>
      </Controls>
    </HomeSection>
  )
}
