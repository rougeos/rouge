import { useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useLocale } from '../../i18n'
import { ProductShot } from '../productShot'
import { DesktopBar } from './desktopBar'
import { HomeIcon } from './homeIcon'

//
// Constants.
//

const WINDOWS = ['files', 'preview'] as const

//
// Props.
//

interface HomeHeroProps {
  readonly title: string
}

//
// Style.
//

const Hero = tiwi.section`
  relative
  isolate
  overflow-clip
  pt-[clamp(2rem,3.2vw,3.5rem)]
  pb-[clamp(3rem,6vw,6rem)]
  text-center
`

const Horizon = tiwi.div`
  absolute
  inset-0
  -z-10
  [background:radial-gradient(ellipse_82%_39%_at_50%_55%,light-dark(#ffb027,#814210),light-dark(#ffdf96,#3a200e)_57%,transparent_100%)]
`

const Copy = tiwi.div`
  mx-auto
  w-[92%]
`

const Product = tiwi.p`
  text-[clamp(21px,2vw,28px)]
  font-semibold
  tracking-[-0.03em]
`

const Title = tiwi.h1`
  mt-2.5
  text-[clamp(48px,7vw,88px)]
  font-semibold
  leading-[1.02]
  tracking-[-0.04em]
  text-balance
  text-primary
`

const Lead = tiwi.p`
  mx-auto
  mt-4
  max-w-[650px]
  text-[clamp(18px,1.7vw,23px)]
  font-medium
  leading-[1.35]
  tracking-[-0.02em]
  text-balance
  text-secondary
`

const Actions = tiwi.div`
  mt-5
  flex
  flex-wrap
  items-center
  justify-center
  gap-x-5
  gap-y-1
  text-sm
  font-medium
  sm:gap-x-7
  sm:text-base
`

const Guide = tiwi(Link)`
  inline-flex
  min-h-11
  items-center
  rounded-full
  bg-[light-dark(var(--color-accent),var(--color-accent-active))]
  px-4
  font-semibold
  text-primary
  shadow-[inset_0_1px_1px_#fff4,0_4px_12px_#a453001a]
  motion-safe:transition-colors
  hover:bg-[light-dark(#ffc131,#945600)]
  focus-visible:ring-4
  focus-visible:ring-focus-ring
  sm:min-h-12
  sm:px-6
`

const Decisions = tiwi(Link)`
  inline-flex
  min-h-11
  items-center
  gap-1
  rounded-md
  text-primary
  underline-offset-4
  hover:underline
  focus-visible:ring-4
  focus-visible:ring-focus-ring
  rtl:[&_svg]:-scale-x-100
`

const Status = tiwi.p`
  mt-4
  inline-flex
  items-center
  gap-2
  text-xs
  font-medium
  text-secondary
  before:size-2
  before:rounded-full
  before:bg-accent
`

const Desktop = tiwi.div`
  relative
  isolate
  mx-auto
  mt-[clamp(1.5rem,2.6vw,2.5rem)]
  w-[92%]
  max-w-[1120px]
  overflow-hidden
  rounded-[clamp(18px,2vw,28px)]
  bg-[url(/home/dunes.svg)]
  bg-cover
  bg-center
  shadow-[0_25px_70px_-18px_#4c20005c,0_6px_20px_-5px_#180c0033]
  before:absolute
  before:inset-0
  before:-z-10
  before:bg-[light-dark(transparent,#3e0e0436)]
  sm:w-[88%]
`

const Workspace = tiwi.div`
  relative
  aspect-[1.25]
  sm:aspect-[2.05]
`

// Each canvas render includes 24 points of surround on every side. Keep the
// native window rim at the clip edge and let the active window cast its shadow.
const Window = tiwi.div`
  absolute
  overflow-hidden
  rounded-[clamp(6px,1vw,14px)]
  bg-chrome
  shadow-window-inactive
  motion-safe:transition-[scale,box-shadow]
  motion-safe:duration-(--motion-state)

  ${{
    app: {
      files: `
        start-[5%]
        top-[9%]
        w-[80%]
        [&_figure]:-mx-[2.45%]
        [&_figure]:-my-[2.45%]
        sm:w-[57%]
      `,
      preview: `
        end-[5%]
        bottom-[6%]
        w-[78%]
        [&_figure]:-mx-[2.63%]
        [&_figure]:-my-[2.63%]
        sm:w-[55%]
      `,
    },
    active: `
      z-10
      shadow-window
    `,
    behind: `scale-[0.975]`,
  }}
`

const FocusWindow = tiwi(Button)`
  absolute
  inset-0
  w-full
  rounded-[inherit]
  focus-visible:outline-4
  focus-visible:-outline-offset-4
  focus-visible:outline-accent
`

const Dock = tiwi.div`
  mx-auto
  mb-3
  flex
  w-fit
  gap-1
  rounded-[22px]
  bg-[light-dark(#fff9efed,#211c19f2)]
  p-1
  shadow-lg
  sm:mb-5
`

const App = tiwi(Button)`
  inline-flex
  min-h-11
  items-center
  gap-2
  rounded-window
  px-3
  text-sm
  font-medium
  text-primary
  hover:bg-fill-2
  focus-visible:ring-2
  focus-visible:ring-focus-ring
  aria-pressed:bg-material-segment
  aria-pressed:shadow-sm
  sm:min-h-12
  sm:px-5
`

const AppIcon = tiwi.span`
  text-[28px]
  sm:text-[32px]
`

const Caption = tiwi.p`
  mx-auto
  mt-7
  w-[88%]
  text-sm
  leading-relaxed
  text-balance
  text-secondary
`

const Tip = tiwi.strong`
  font-semibold
  text-primary
`

//
// Component.
//

export const HomeHero: FC<HomeHeroProps> = props => {
  const { title } = props
  const { t, localize } = useLocale()
  const [active, setActive] = useState<typeof WINDOWS[number]>('preview')

  return (
    <Hero>
      <Horizon aria-hidden="true" />
      <Copy>
        <Product>{t('home.product', { brand: BRAND.name })}</Product>
        <Title>{title}</Title>
        <Lead>{t('home.lead')}</Lead>
        <Actions>
          <Guide to={localize('/guide')}>{t('home.cta.guide')}</Guide>
          <Decisions to={localize('/rfds')}>{t('home.cta.rfds')}<HomeIcon name="next" /></Decisions>
        </Actions>
        <Status>{t('brand.statusLabel')}</Status>
      </Copy>

      <Desktop role="group" aria-label={t('home.desktop')}>
        <DesktopBar app={t(`home.${active}`)} />
        <Workspace>
          {WINDOWS.map(app => (
            <Window key={app} $app={app} $active={app === active} $behind={app !== active}>
              <ProductShot shotId={app} alt={t(`home.${app}.alt`)} isPriority isFramed={false} />
              {app !== active && (
                <FocusWindow
                  tabIndex={-1}
                  aria-label={t(`home.${app}`)}
                  onClick={() => setActive(app)}
                />
              )}
            </Window>
          ))}
        </Workspace>
        <Dock role="group" aria-label={t('home.dock')}>
          {WINDOWS.map(app => (
            <App key={app} aria-pressed={app === active} onClick={() => setActive(app)}>
              <AppIcon><HomeIcon name={app} isTile /></AppIcon>
              {t(`home.${app}`)}
            </App>
          ))}
        </Dock>
      </Desktop>
      <Caption>
        <Tip>{t('home.tip')}</Tip>{' '}{t('home.caption')}
      </Caption>
    </Hero>
  )
}
