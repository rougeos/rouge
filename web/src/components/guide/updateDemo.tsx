import { useEffect, useState } from 'react'
import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useLocale } from '../../i18n'
import { GuideIcon } from './guideIcon'

//
// Constants.
//

const SLOTS = {
  initial: ['running', 'empty'],
  download: ['running', 'loading'],
  staged: ['running', 'ready'],
  success: ['previous', 'running'],
  retry: ['previous', 'trying'],
  rollback: ['running', 'skipped'],
} as const
const PRIMARY_ACTIONS = {
  initial: { label: 'boot.download', next: 'download' },
  download: { label: 'boot.progress', next: 'download' },
  staged: { label: 'boot.restart', next: 'success' },
  success: { label: 'guide.reset', next: 'initial' },
  retry: { label: 'guide.reset', next: 'initial' },
  rollback: { label: 'guide.reset', next: 'initial' },
} as const
const RECORDS = ['D18', 'D141', 'D185', 'D425']

//
// Style.
//

const Simulator = tiwi.div`
  guide-stage
  guide-circuit
  grid
  items-center
  gap-9
  p-6
  text-white
  sm:p-12
  md:grid-cols-[1fr_1.2fr]
  lg:gap-20
  lg:p-20
`

const Slots = tiwi.div`
  grid
  grid-cols-2
  gap-3
  sm:gap-5
`

const Slot = tiwi.div`
  guide-slot
  flex
  min-h-44
  flex-col
  justify-between
  gap-5
  rounded-4xl
  p-4
  transition
  sm:min-h-52
  sm:p-6
`

const Letter = tiwi.span`
  text-5xl
  font-medium
  tracking-tight
  sm:text-6xl
`

const SlotStatus = tiwi.span`
  flex
  flex-wrap
  items-center
  gap-2
  text-sm
  font-medium
  before:size-2
  before:rounded-full
  before:bg-current
  sm:text-base
`

const Data = tiwi.div`
  col-span-full
  flex
  flex-wrap
  items-center
  gap-3
  rounded-3xl
  bg-white/10
  p-4
  text-sm
  text-white/85
  sm:px-6
`

const UserFolder = tiwi.code`
  me-auto
  text-base
  font-semibold
`

const Status = tiwi.div`
  min-h-36
`

const State = tiwi.h3`
  text-2xl
  font-semibold
  tracking-tight
  sm:text-3xl
`

const Detail = tiwi.p`
  mt-3
  text-pretty
  leading-relaxed
  text-white/75
`

const Actions = tiwi.div`
  mt-5
  flex
  min-h-28
  flex-col
  items-start
  gap-2
`

const Action = tiwi.button`
  guide-action
  bg-amber-400
  text-accent-ink
  aria-disabled:opacity-60
  aria-disabled:cursor-default

  ${{
    alternate: `
      bg-white/15
      text-white
    `,
  }}
`

const Progress = tiwi.div`
  h-1.5
  w-full
  overflow-hidden
  rounded-full
  bg-white/15
  after:block
  after:h-full
  after:[transform-origin:0_50%]
  after:bg-amber-400
  motion-safe:after:animate-[guide-fill_1s_linear]
  rtl:after:[transform-origin:100%_50%]
`

const Footer = tiwi.div`
  guide-muted
  mt-6
  flex
  flex-wrap
  items-center
  justify-between
  gap-3
  text-sm
  leading-relaxed
`

const Records = tiwi.div`
  flex
  gap-4
  font-mono
`

const RecordLink = tiwi.a`
  underline
  decoration-accent
  underline-offset-4
  hover:text-primary
`

//
// Component.
//

export const UpdateDemo: FC = () => {
  const { t, localize } = useLocale()
  const [step, setStep] = useState<keyof typeof SLOTS>('initial')
  const [attempt, setAttempt] = useState(1)
  const primary = PRIMARY_ACTIONS[step]

  useEffect(() => {
    if (step !== 'download' && step !== 'retry') {
      return
    }
    const timer = window.setTimeout(() => {
      if (step === 'download') {
        setStep('staged')
      } else if (attempt < 3) {
        setAttempt(attempt + 1)
      } else {
        setStep('rollback')
        setAttempt(1)
      }
    }, 1000)
    return () => window.clearTimeout(timer)
  }, [step, attempt])

  return (
    <>
      <Simulator>
        <Slots>
          {SLOTS[step].map((status, i) => (
            <Slot key={i} data-slot={status}>
              <GuideIcon name="drive" size={26} />
              <Letter>{t(i === 0 ? 'boot.a' : 'boot.b')}</Letter>
              <SlotStatus>{t(`boot.${status}`)}</SlotStatus>
            </Slot>
          ))}
          <Data>
            <GuideIcon name="lock" />
            <UserFolder dir="ltr">{t('homeDemo.user.path')}</UserFolder>
            {t('boot.pinned')}
          </Data>
        </Slots>
        <div>
          <Status role="status" aria-atomic="true">
            <State>{t(`boot.${step}.title`, { attempt })}</State>
            <Detail>{t(`boot.${step}.detail`, { brand: BRAND.name })}</Detail>
          </Status>
          <Actions>
            <Action
              aria-disabled={step === 'download'}
              onClick={() => {
                setStep(primary.next)
                setAttempt(1)
              }}
            >
              {t(primary.label)}
            </Action>
            {(step === 'staged' || step === 'success' || step === 'retry') && (
              <Action $alternate aria-disabled={step === 'retry'} onClick={() => setStep('retry')}>
                {t('boot.fail')}
              </Action>
            )}
            {(step === 'download' || step === 'retry') && <Progress key={attempt} />}
          </Actions>
        </div>
      </Simulator>
      <Footer>
        <span>{t('boot.example')}</span>
        <Records>
          {RECORDS.map(id => <RecordLink key={id} href={localize(`/rfds/${id}`)}>{id}</RecordLink>)}
        </Records>
      </Footer>
    </>
  )
}
