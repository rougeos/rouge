import { useRef, useState } from 'react'
import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useTranslations } from '../../i18n'
import { GuideIcon } from './guideIcon'
import { Ridge } from './ridge'

//
// Props.
//

interface SafetyScreenProps {
  readonly scenario: 'frozen' | 'mic' | 'login' | 'drive' | 'hung'
  readonly icon: 'expand' | 'mic' | 'updates' | 'drive' | 'move'
}

//
// Style.
//

const Stage = tiwi.div`
  guide-stage
  guide-sky
  relative
  isolate
  shadow-lg
`

const Backdrop = tiwi.div`
  absolute
  inset-0
  -z-10
  transition
  ${{
    full: `
      guide-circuit
      brightness-[.65]
    `,
  }}
`

const Menu = tiwi.div`
  guide-glass
  flex
  h-10
  items-center
  gap-4
  px-5
  text-sm
  font-medium
`

const App = tiwi.span`
  font-semibold
`

const Menus = tiwi.span`
  me-auto
  hidden
  gap-5
  sm:flex
`

const Indicators = tiwi.div`
  ms-auto
  flex
  items-center
  gap-3
`

const Playback = tiwi.div`
  absolute
  inset-x-6
  bottom-4
  flex
  items-center
  gap-4
  font-mono
  text-xs
  text-white
  sm:bottom-7
  sm:inset-x-10
`

const Track = tiwi.div`
  h-1
  grow
  rounded-full
  bg-white/25
  before:block
  before:h-full
  before:w-[38%]
  before:rounded-full
  before:bg-amber-400
`

const Light = tiwi.span`
  flex
  items-center
  gap-1.5
  text-xs
  font-semibold
  before:size-2.5
  before:rounded-full
  before:bg-amber-500
  before:ring-4
  before:ring-amber-400/20
`

const Screen = tiwi.div`
  grid
  min-h-[320px]
  place-items-center
  px-5
  py-10
  sm:min-h-[408px]
`

const Message = tiwi.div`
  guide-glass
  guide-pop
  flex
  w-full
  max-w-[330px]
  flex-col
  items-center
  gap-4
  rounded-[22px]
  px-5
  py-6
  text-center
`

const Answer = tiwi.button`
  guide-action
  min-w-24
  guide-primary

  ${{
    secondary: `
      bg-fill-2
      text-primary
    `,
  }}
`

const Actions = tiwi.div`
  flex
  flex-wrap
  justify-center
  gap-2
`

const Window = tiwi.div`
  w-3/4
  max-w-96
  overflow-clip
  rounded-window
  bg-surface-1
  shadow-window
`

const Handle = tiwi.button`
  flex
  min-h-12
  w-full
  touch-none
  select-none
  items-center
  justify-center
  gap-2
  bg-chrome
  text-sm
  font-semibold
  focus-visible:-outline-offset-4
  [cursor:grab]!
  active:[cursor:grabbing]!
`

const Loading = tiwi.div`
  flex
  h-32
  flex-col
  items-center
  justify-center
  gap-3
  text-sm
`

const Spinner = tiwi.span`
  size-7
  rounded-full
  border-[3px]
  border-fill-3
  border-t-accent
  motion-safe:animate-spin
`

const Note = tiwi.p`
  guide-muted
  mt-6
  min-h-[4.8em]
  text-pretty
  leading-relaxed
  sm:min-h-[3.2em]
`

//
// Component.
//

export const SafetyScreen: FC<SafetyScreenProps> = props => {
  const { scenario, icon } = props
  const t = useTranslations()
  const [outcome, setOutcome] = useState<'active' | 'done' | 'denied'>('active')
  const [position, setPosition] = useState({ x: 0, y: 0 })
  const drag = useRef<{ x: number, y: number } | undefined>(undefined)
  const isActive = outcome === 'active'
  const hasMic = scenario === 'mic' && isActive
  const isFull = hasMic || (scenario === 'frozen' && isActive)
  const hasIndicator = scenario === 'login' && outcome === 'done'

  return (
    <div>
      <Stage>
        <Backdrop $full={isFull}><Ridge /></Backdrop>
        <Menu>
          <App>{isFull ? t('safety.player') : BRAND.name}</App>
          <Menus>
            <span>{t('safety.file')}</span>
            <span>{t('safety.edit')}</span>
            <span>{t('safety.view')}</span>
          </Menus>
          <Indicators>
            {hasMic && <Light>{t('safety.indicator')}</Light>}
            {hasIndicator && <GuideIcon name="updates" size={16} />}
            <GuideIcon name="signal" size={17} />
            <GuideIcon name="battery" size={20} />
            <time>{t('safety.time')}</time>
          </Indicators>
        </Menu>
        <Screen>
          {scenario === 'hung' ? (
            <Window style={{ transform: `translate(${position.x}px, ${position.y}px)` }}>
              <Handle
                onPointerDown={event => {
                  event.currentTarget.setPointerCapture(event.pointerId)
                  drag.current = { x: event.clientX - position.x, y: event.clientY - position.y }
                }}
                onLostPointerCapture={() => { drag.current = undefined }}
                onPointerMove={event => {
                  const start = drag.current
                  if (!start || !event.currentTarget.hasPointerCapture(event.pointerId)) {
                    return
                  }
                  const limit = event.currentTarget.clientWidth / 6
                  setPosition({
                    x: Math.max(-limit, Math.min(limit, event.clientX - start.x)),
                    y: Math.max(-60, Math.min(60, event.clientY - start.y)),
                  })
                }}
                onClick={event => {
                  if (event.detail === 0) {
                    setPosition({ x: 0, y: position.y > 0 ? -48 : 48 })
                  }
                }}
              >
                <GuideIcon name="move" />{t('safety.drag')}
              </Handle>
              <Loading><Spinner />{t('safety.busy')}</Loading>
            </Window>
          ) : (
            <Message>
              <GuideIcon name={isActive ? icon : 'check'} size={37} />
              <strong role="status">
                {outcome === 'denied' ? t('safety.denied') :
                  t(`safety.${scenario}.${isActive ? 'question' : 'result'}`)}
              </strong>
              <Actions>
                {isActive && scenario === 'login' && (
                  <Answer $secondary onClick={() => setOutcome('denied')}>{t('safety.deny')}</Answer>
                )}
                <Answer onClick={() => setOutcome(isActive ? 'done' : 'active')}>
                  {isActive ? t(`safety.${scenario}.action`) : t('guide.reset')}
                </Answer>
              </Actions>
            </Message>
          )}
        </Screen>
        {isFull && (
          <Playback aria-hidden="true">
            <GuideIcon name="pause" size={16} />
            <Track />
            {t('safety.elapsed')}
          </Playback>
        )}
      </Stage>
      <Note>{t(`safety.${scenario}.detail`)}</Note>
    </div>
  )
}
