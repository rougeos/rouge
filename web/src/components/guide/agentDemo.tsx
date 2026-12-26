import { useState } from 'react'
import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { GuideIcon } from './guideIcon'

//
// Constants.
//

const TOOLS = ['apps', 'find_actions', 'read', 'run', 'look', 'act', 'wait'] as const
const STEPS = {
  access: 'apps',
  read: 'read',
  confirm: 'run',
  sent: undefined,
  stopped: undefined,
  denied: undefined,
} as const

//
// Style.
//

const Workshop = tiwi.div`
  guide-stage
  grid
  items-center
  gap-7
  p-5
  sm:p-10
  lg:grid-cols-[2fr_3fr]
  lg:gap-16
  lg:p-16
`

const Label = tiwi.h3`
  guide-label
  guide-muted
  mb-5
`

const Tools = tiwi.div`
  flex
  flex-wrap
  gap-2
`

const Tool = tiwi.button`
  min-h-9
  font-mono
  hover:underline
  underline-offset-4
  rounded-md
  bg-fill-2
  px-2.5
  py-1
  text-sm
  leading-normal
  transition-colors

  ${{
    active: `
      bg-accent
      text-accent-ink
    `,
  }}
`

const Meaning = tiwi.p`
  guide-muted
  mt-3
  min-h-[3.25em]
  text-sm
  leading-relaxed
`

const Call = tiwi.code`
  mt-4
  block
  border-t
  border-line-1
  pt-4
  text-sm
  leading-relaxed
  text-syntax-type
  [overflow-wrap:anywhere]
`

const Panel = tiwi.div`
  overflow-hidden
  rounded-window
  bg-surface-1
  shadow-[var(--guide-shadow)]
`

const Toolbar = tiwi.div`
  flex
  min-h-16
  flex-wrap
  items-center
  gap-2
  bg-fill-1
  px-4
  py-2
  text-sm
  font-semibold
`

const Badge = tiwi.span`
  flex
  items-center
  gap-1.5
  rounded-full
  bg-accent-tint
  px-3
  py-1.5
  text-xs
  before:size-2
  before:rounded-full
  before:bg-accent
`

const Stop = tiwi.button`
  guide-action
  ms-auto
  min-h-9
  gap-1
  bg-danger/10
  px-3
  text-syntax-tag
`

const Body = tiwi.div`
  p-5
  sm:p-8
`

const Title = tiwi.h3`
  text-xl
  font-semibold
  tracking-tight
  text-pretty
`

const Text = tiwi.p`
  guide-muted
  mt-3
  min-h-[4.8em]
  leading-relaxed
  text-pretty
`

const Buttons = tiwi.div`
  mt-6
  flex
  flex-wrap
  justify-end
  gap-2
`

const Button = tiwi.button`
  guide-action
  guide-primary
  ${{
    decline: `
      bg-fill-2
      text-primary
    `,
  }}
`

const Note = tiwi.p`
  guide-muted
  mx-auto
  mt-7
  max-w-[70ch]
  text-center
  leading-relaxed
  text-pretty
`

//
// Component.
//

export const AgentDemo: FC = () => {
  const t = useTranslations()
  const [step, setStep] = useState<keyof typeof STEPS>('access')
  const [selected, setSelected] = useState<(typeof TOOLS)[number]>()
  const advance = (next: keyof typeof STEPS) => {
    setSelected(undefined)
    setStep(next)
  }
  const toolInView = selected ?? STEPS[step] ?? 'apps'
  const isUsingMail = step === 'read' || step === 'confirm'
  const canDecline = step === 'access' || step === 'confirm'

  return (
    <>
      <Workshop>
        <div>
          <Label>{t('agent.tools')}</Label>
          <Tools role="group" aria-label={t('agent.inspect')} dir="ltr">
            {TOOLS.map(tool => (
              <Tool
                key={tool}
                $active={toolInView === tool}
                aria-pressed={toolInView === tool}
                onClick={() => setSelected(tool)}
              >
                {t(`agent.tool.${tool}`)}
              </Tool>
            ))}
          </Tools>
          <Meaning role="status">{t(`agent.about.${toolInView}`)}</Meaning>
          <Call dir="ltr">{t(`agent.${step}.call`)}</Call>
        </div>
        <Panel>
          <Toolbar>
            <GuideIcon name="mail" />
            {t('agent.mail')}
            {isUsingMail && (
              <>
                <Badge>{t('agent.badge')}</Badge>
                <Stop onClick={() => advance('stopped')}>
                  <GuideIcon name="stop" size={16} />{t('agent.stop')}
                </Stop>
              </>
            )}
          </Toolbar>
          <Body>
            <div role="status" aria-atomic="true">
              <Title>{t(`agent.${step}.title`)}</Title>
              <Text>{t(`agent.${step}.detail`)}</Text>
            </div>
            <Buttons>
              {canDecline && (
                <Button $decline onClick={() => advance('denied')}>{t('agent.deny')}</Button>
              )}
              {step === 'access' ? (
                <Button onClick={() => advance('read')}>{t('agent.allow')}</Button>
              ) : step === 'read' ? (
                <Button onClick={() => advance('confirm')}>{t('agent.review')}</Button>
              ) : step === 'confirm' ? (
                <Button onClick={() => advance('sent')}>{t('agent.send')}</Button>
              ) : (
                <Button onClick={() => advance('access')}>{t('guide.reset')}</Button>
              )}
            </Buttons>
          </Body>
        </Panel>
      </Workshop>
      <Note>{t('agent.note')}</Note>
    </>
  )
}
