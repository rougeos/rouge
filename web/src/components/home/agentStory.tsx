import { useEffect, useRef, useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useTranslations } from '../../i18n'
import { LakeFiles } from './lakeFiles'
import { MenuBar } from '../scene/menuBar'
import { PhotoPeek } from './photoPeek'
import { Replay } from '../scene/replay'
import { Rewind } from './rewind'

//
// Constants.
//

const STEPS = [
  { id: 'ask', text: 'request', clock: 'startTime' },
  { id: 'hold', text: 'progress', clock: 'sortTime' },
  { id: 'rewind', text: 'restore', clock: 'endTime' },
] as const

//
// Style.
//

const Section = tiwi.section`
  hv-chapter
  hv-agents
`

const Inner = tiwi.div`
  site-frame
`

const Intro = tiwi.div`
  hv-intro
`

const Eyebrow = tiwi.p`
  hv-eyebrow
`

const Heading = tiwi.h2`
  hv-heading
`

const Lead = tiwi.p`
  hv-lead
`

const Sequence = tiwi.div`
  hv-sequence
`

const Beat = tiwi.article`
  hv-beat
`

const Caption = tiwi.div`
  hv-caption
`

const Title = tiwi.h3`
  hv-title
`

const Jump = tiwi(Button)`
  hv-jump
`

const Copy = tiwi.p`
  hv-body
`

const Stage = tiwi.div`
  hv-stage
  hv-lake
`

const Light = tiwi.span`
  hv-light
`

const Panel = tiwi.div`
  hv-window
  hv-agent
`

const TitleBar = tiwi.div`
  hv-titlebar
`

const Request = tiwi.p`
  hv-request
`

const Consent = tiwi.div`
  hv-dialog
`

const Actions = tiwi.div`
  hv-buttons
`

const Deny = tiwi(Button)`
  hv-button
`

const Allow = tiwi(Button)`
  hv-button
  hv-default
`

const Sorting = tiwi.div`
  hv-sorting
`

const Progress = tiwi.progress`
  hv-progress
`

const Stop = tiwi(Button)`
  hv-button
  hv-stop
`

//
// Component.
//

export const AgentStory: FC = () => {
  const t = useTranslations()
  const sequence = useRef<HTMLDivElement>(null)
  const [step, setStep] = useState<(typeof STEPS)[number]['id']>('ask')
  const [consent, setConsent] = useState<'pending' | 'denied' | 'granted'>('pending')
  const [count, setCount] = useState(96)
  const [isStopped, setIsStopped] = useState(false)

  function selectStep(next: typeof step) {
    setStep(next)
    if (next === 'ask') {
      setConsent('pending')
    }
    if (next === 'hold') {
      setIsStopped(false)
      setCount(window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 96 : 72)
    }
    const stage = sequence.current
    if (stage && window.matchMedia('(min-width: 768px)').matches && stage.getBoundingClientRect().top < 52) {
      stage.scrollIntoView({ block: 'start' })
    }
  }

  useEffect(() => {
    if (step !== 'ask' || consent !== 'granted') {
      return
    }
    const timer = window.setTimeout(() => {
      selectStep('hold')
      if (window.matchMedia('(width < 768px)').matches) {
        document.getElementById('beat-hold')?.scrollIntoView({ block: 'start' })
      }
    }, window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : 600)
    return () => window.clearTimeout(timer)
  }, [step, consent])

  useEffect(() => {
    if (step !== 'hold' || isStopped || count >= 96) {
      return
    }
    const timer = window.setTimeout(() => setCount(count + 1), 2200 / 24)
    return () => window.clearTimeout(timer)
  }, [step, isStopped, count])

  return (
    <Section data-header-tone="obsidian" data-tone="obsidian" aria-labelledby="agents-title">
      <Inner>
        <Intro>
          <Eyebrow>{t('home.agents.eyebrow')}</Eyebrow>
          <Heading id="agents-title">{t('home.agents.title')}</Heading>
          <Lead>{t('home.agents.lead')}</Lead>
        </Intro>
        <Sequence ref={sequence}>
          {STEPS.map(({ id, text, clock }) => {
            const isActive = step === id
            const isRunning = id === 'ask' ? consent === 'granted' && isActive : id === 'hold' && !isStopped
            return (
              <Beat key={id} id={`beat-${id}`} data-current={isActive}>
                <Caption>
                  <Title>
                    <Jump
                      type="button"
                      aria-controls={`lake-${id}`}
                      aria-current={isActive ? 'step' : undefined}
                      onClick={() => selectStep(id)}
                    >
                      {t(`home.agents.${id}`)}
                    </Jump>
                  </Title>
                  <Copy>{t(`home.agents.${text}`, { brand: BRAND.name })}</Copy>
                  {id === 'hold' && <Copy>{t('home.agents.halt')}</Copy>}
                </Caption>
                <Stage id={`lake-${id}`}>
                  <MenuBar app={t('home.scene.files')} clock={t(`home.agents.${clock}`)}>
                    {isRunning && <Light role="img" aria-label={t('home.agents.agent')} />}
                  </MenuBar>
                  {id === 'rewind' ? (
                    <Rewind />
                  ) : (
                    <>
                      <LakeFiles count={id === 'ask' ? 0 : count} isArchived={id === 'hold'} />
                      {id === 'hold' && <PhotoPeek status="moved" />}
                      <Panel>
                        <TitleBar>{t('home.agents.agent')}</TitleBar>
                        <Request>{t('home.agents.task')}</Request>
                        {id === 'ask' && consent === 'pending' && (
                          <Consent>
                            {t('home.agents.consent')}
                            <Actions>
                              <Deny type="button" onClick={() => setConsent('denied')}>{t('home.deny')}</Deny>
                              <Allow type="button" onClick={() => setConsent('granted')}>{t('home.allow')}</Allow>
                            </Actions>
                          </Consent>
                        )}
                        {id === 'ask' && consent !== 'pending' && <Replay onReplay={() => selectStep('ask')} />}
                        {id === 'hold' && (
                          <Sorting>
                            {t('home.agents.counter', { count })}
                            <Progress value={count} max={214} aria-label={t('home.lake.folder')} />
                            <Stop
                              type="button"
                              disabled={isStopped}
                              onClick={() => {
                                setStep('hold')
                                setIsStopped(true)
                              }}
                            >
                              {t('home.agents.stop')}
                            </Stop>
                            {isStopped && <Replay onReplay={() => selectStep('hold')} />}
                          </Sorting>
                        )}
                      </Panel>
                    </>
                  )}
                </Stage>
              </Beat>
            )
          })}
        </Sequence>
      </Inner>
    </Section>
  )
}
