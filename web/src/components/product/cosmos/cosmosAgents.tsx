import { useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../../brand'
import { useLocale } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import { CosmosSection } from './cosmosSection'
import { PAGES } from './previewData'
import { SiteIcon } from './siteIcon'
import { Timetable } from './timetable'

//
// Style.
//

const Scene = tiwi.div`
  product-stage
  cosmos-night
`

const Window = tiwi.div`
  cosmos-window
  mx-auto
  my-[5cqw]
  w-[91%]
  rounded-window
  p-2
  text-xs
  @min-[920px]:w-[86%]
`

const Toolbar = tiwi.div`
  flex
  h-10
  items-center
  justify-between
  gap-4
  px-2
  pb-2
  @min-[640px]:h-12
`

const Lights = tiwi.div`
  cosmos-lights
  hidden
  @min-[640px]:block
`

const Url = tiwi.div`
  flex
  h-7
  flex-1
  items-center
  justify-center
  gap-2
  rounded-md
  bg-material-control
  shadow-xs
  @min-[640px]:max-w-[45%]
`

const Split = tiwi.div`
  grid
  gap-2
  @min-[640px]:grid-cols-[1fr_46%]
  @min-[920px]:grid-cols-[19%_1fr_35%]
`

const Sidebar = tiwi.div`
  flex
  gap-1.5
  @min-[640px]:@max-[920px]:col-span-2
  @min-[920px]:flex-col
  @min-[920px]:px-1.5
  @min-[920px]:pt-2
`

const Status = tiwi.div`
  flex
  flex-1
  items-center
  gap-2
  rounded-lg
  p-2
  text-xs
  font-medium
  first:bg-material-segment
  first:shadow-sm
  @min-[920px]:flex-none
  @max-[420px]:text-[11px]
  @max-[420px]:gap-1
  @max-[420px]:px-1
`

const State = tiwi.span`
  ms-auto
  flex
  items-center
  gap-1
  text-[11px]
  text-secondary
  before:size-[7px]
  before:rounded-full
  before:bg-positive
  ${{
    working: `before:bg-accent`,
    stopped: `before:bg-fill-5`,
  }}
`

const Website = tiwi.div`
  min-h-[170px]
  overflow-hidden
  rounded-window-card
  shadow-sm
`

const Panel = tiwi.div`
  flex
  flex-col
  items-start
  gap-4
  rounded-window-card
  bg-surface-1
  p-4
  text-[clamp(13px,1.35cqw,16px)]
  leading-[1.42]
  tracking-[-0.01em]
  shadow-sm
  @min-[980px]:gap-5
  @min-[980px]:p-5
`

const Header = tiwi.div`
  flex
  items-center
  gap-2
  font-semibold
  [&_svg]:[color:var(--color-accent-ink)]
`

const Access = tiwi.div`
  flex
  items-center
  gap-2
  text-xs
  font-medium
  text-secondary
`

const Question = tiwi.p`
  ms-4
  self-end
  rounded-2xl
  rounded-ee-sm
  bg-accent-tint
  px-3.5
  py-2.5
  text-pretty
`

const Task = tiwi.div`
  mt-auto
  flex
  w-full
  items-center
  justify-between
  gap-2
  border-t
  border-line-1
  pt-3
  text-xs
  text-secondary
`

const Stop = tiwi(Button)`
  inline-flex
  h-8
  shrink-0
  items-center
  gap-2
  rounded-full
  bg-fill-2
  px-3
  font-medium
  text-primary
  hover:bg-fill-3
  ${{
    working: `before:size-2 before:rounded-[2px] before:bg-current`,
  }}
`

const Control = tiwi.p`
  mx-auto
  mt-6
  max-w-[690px]
  text-center
  text-base
  leading-snug
  font-medium
  text-balance
  text-secondary
  sm:text-lg
  sm:leading-snug
`

const Availability = tiwi.p`
  mt-3
  text-center
  text-xs
  leading-relaxed
  text-balance
  text-secondary
  [&_a]:underline
  [&_a]:underline-offset-2
`

//
// Component.
//

export const CosmosAgents: FC = () => {
  const { t, localize } = useLocale()
  const [isWorking, setIsWorking] = useState(true)
  return (
    <CosmosSection id="agents" title={t('cosmos.agentTitle')} introduction={t('cosmos.agentIntro')}>
      <Scene>
        <Window>
          <Toolbar>
            <Lights aria-hidden="true" />
            <Url><ProductGlyph name="lock" size={14} />{PAGES.train.url}</Url>
            <ProductGlyph name="split" />
          </Toolbar>
          <Split>
            <Sidebar>
              <Status>
                <SiteIcon site="train" size={16} />
                {t('cosmos.train')}
                <State $working={isWorking} $stopped={!isWorking}>
                  {t(isWorking ? 'cosmos.working' : 'cosmos.stopped')}
                </State>
              </Status>
              <Status>
                <SiteIcon site="mail" size={16} />
                {t('cosmos.mail')}
                <State>{t('cosmos.ready')}</State>
              </Status>
            </Sidebar>
            <Website><Timetable /></Website>
            <Panel>
              <Header><ProductGlyph name="agent" size={21} />{t('cosmos.agentLabel')}</Header>
              <Access>
                <SiteIcon site="train" size={16} />
                <SiteIcon site="mail" size={16} />
                {t('cosmos.access')}
              </Access>
              <Question>{t('cosmos.question')}</Question>
              <p>{t('cosmos.answer')}</p>
              <Task aria-live="polite">
                {t(isWorking ? 'cosmos.followup' : 'cosmos.stopped')}
                <Stop $working={isWorking} onClick={() => setIsWorking(!isWorking)}>
                  {t(isWorking ? 'cosmos.stop' : 'cosmos.restart')}
                </Stop>
              </Task>
            </Panel>
          </Split>
        </Window>
      </Scene>
      <Control>{t('cosmos.control')}</Control>
      <Availability>
        {t('cosmos.agentNote', { brand: BRAND.name })}{' '}
        <Link to={localize('/rfds/D512')}>{t('cosmos.aboutAgents')}</Link>
      </Availability>
    </CosmosSection>
  )
}
