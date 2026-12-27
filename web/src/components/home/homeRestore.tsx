import { useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { HomeIcon } from './homeIcon'
import { HomeSection } from './homeSection'
import { RidgePhoto } from './ridgePhoto'

//
// Props.
//

interface HomeRestoreProps {
  readonly title: string
}

//
// Style.
//

const Studio = tiwi.div`
  relative
  isolate
  grid
  place-items-center
  gap-6
  overflow-hidden
  rounded-[28px]
  p-[clamp(1rem,3.5vw,3rem)]
  [background:radial-gradient(ellipse_at_0%_0%,#ffdf99,transparent_66%),linear-gradient(145deg,#ffa774,#db7b78_39%,#665698_76%,#212857)]
  before:absolute
  before:inset-0
  before:-z-10
  before:[background:repeating-radial-gradient(ellipse_72%_110%_at_100%_130%,transparent_0_22px,#fff2_23px,transparent_24px)]
`

const Activity = tiwi.div`
  flex
  min-h-16
  w-full
  max-w-sm
  items-center
  gap-3
  rounded-window
  bg-surface-1
  px-3
  py-2
  text-sm
  font-semibold
  shadow-menu
  md:me-auto
`

const Avatar = tiwi.span`
  text-[36px]
`

const Permission = tiwi.p`
  mt-0.5
  text-xs
  font-normal
  text-secondary
`

const Stop = tiwi(Button)`
  ms-auto
  inline-flex
  min-h-10
  items-center
  gap-2
  rounded-full
  bg-fill-2
  px-3
  text-xs
  hover:bg-fill-3
  focus-visible:ring-4
  focus-visible:ring-focus-ring
  before:size-2.5
  before:rounded-[2px]
  before:bg-danger
`

const Snapshot = tiwi.figure`
  relative
  my-4
  w-[90%]
  max-w-[400px]
  -rotate-3
  rounded-3xl
  bg-surface-1
  p-2
  shadow-floating
  motion-safe:transition-transform
  motion-safe:duration-(--motion-move)
  before:absolute
  before:inset-0
  before:-z-10
  before:-translate-y-2
  before:rotate-6
  before:rounded-3xl
  before:bg-surface-1/60
  before:shadow-lg
  sm:p-3
  md:mt-0

  ${{
    restored: `
      rotate-0
      before:hidden
    `,
  }}
`

const File = tiwi.figcaption`
  flex
  flex-wrap
  items-center
  justify-between
  gap-1
  px-2
  pt-3
  pb-1
  min-h-10
  text-sm
  font-semibold
  sm:text-base
`

const Location = tiwi.span`
  text-xs
  font-normal
  text-secondary
`

const History = tiwi.div`
  flex
  w-full
  max-w-[610px]
  flex-wrap
  items-center
  justify-center
  gap-x-7
  gap-y-4
  rounded-[22px]
  bg-surface-1
  px-5
  py-4
  shadow-dialog
`

const Timeline = tiwi.div`
  min-w-[180px]
  flex-1
  text-xs
  font-medium
`

const Times = tiwi.div`
  flex
  justify-between
  gap-2
`

const Scale = tiwi.div`
  relative
  mb-2
  h-4
  [background:repeating-linear-gradient(90deg,var(--color-line-2)_0_1px,transparent_1px_8px)]
  before:absolute
  before:inset-y-0
  before:start-0
  before:w-1
  before:rounded-full
  before:bg-accent
  motion-safe:before:transition-[inset-inline-start]
  motion-safe:before:duration-(--motion-move)

  ${{
    restored: `before:start-[calc(100%-4px)]`,
  }}
`

const Restore = tiwi(Button)`
  inline-flex
  min-h-11
  items-center
  gap-2
  rounded-full
  bg-[light-dark(var(--color-accent),var(--color-accent-active))]
  px-5
  text-sm
  font-semibold
  text-primary
  hover:bg-[light-dark(#ffc131,#945600)]
  focus-visible:ring-4
  focus-visible:ring-focus-ring
  [&_svg]:text-xl
`

//
// Component.
//

export const HomeRestore: FC<HomeRestoreProps> = props => {
  const { title } = props
  const t = useTranslations()
  const [state, setState] = useState<'running' | 'stopped' | 'restored'>('running')
  const isRestored = state === 'restored'

  return (
    <HomeSection title={title} introduction={t('home.undo.intro')} isTinted>
      <Studio role="group" aria-label={t('home.undo.demo')}>
        <Activity>
          <Avatar><HomeIcon name="assistant" isTile /></Avatar>
          <div role="status">
            {t(state === 'running' ? 'home.undo.running' : 'home.undo.stopped')}
            <Permission>{t('home.undo.approved')}</Permission>
          </div>
          {state === 'running' && <Stop onClick={() => setState('stopped')}>{t('home.undo.stop')}</Stop>}
        </Activity>

        <Snapshot $restored={isRestored}>
          <RidgePhoto alt={t('home.undo.photo')} />
          <File>
            {t('home.undo.file')}
            <Location role="status">{t(isRestored ? 'home.undo.restored' : 'home.undo.archive')}</Location>
          </File>
        </Snapshot>

        <History>
          <Timeline>
            <Scale $restored={isRestored} />
            <Times><span>{t('home.undo.earlier')}</span><span>{t('home.undo.now')}</span></Times>
          </Timeline>
          <Restore onClick={() => setState(isRestored ? 'running' : 'restored')}>
            <HomeIcon name="history" />{t(isRestored ? 'home.undo.replay' : 'home.undo.restore')}
          </Restore>
        </History>
      </Studio>
    </HomeSection>
  )
}
