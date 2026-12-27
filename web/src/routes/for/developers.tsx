import type { FC } from 'react'
import { createFileRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { AudienceFeature } from '../../components/audience/audienceFeature'
import { AudienceIcon } from '../../components/audience/audienceIcon'
import { AudiencePage } from '../../components/audience/audiencePage'
import { DeveloperHero } from '../../components/audience/developerHero'
import { HomeFolders } from '../../components/audience/homeFolders'
import { useTranslations } from '../../i18n'
import { audienceHead } from '../../lib/audienceHead'

//
// Constants.
//

const DETAILS = [
  { icon: 'code', title: 'audience.mit', body: 'audience.mit.body' },
  { icon: 'chip', title: 'dev.arch', body: 'dev.arch.body' },
  { icon: 'book', title: 'dev.rfds', body: 'dev.rfds.body' },
  { icon: 'box', title: 'dev.packages', body: 'dev.packages.body' },
  { icon: 'disk', title: 'audience.usb', body: 'audience.usb.body' },
  { icon: 'keyboard', title: 'dev.keys', body: 'dev.keys.body' },
] as const

const EVENTS = [
  { time: '10:00', label: 'dev.agent.saved', icon: 'disk' },
  { time: '10:06', label: 'dev.agent.edit', icon: 'code' },
  { time: '10:15', label: 'dev.agent.restore', icon: 'history' },
] as const

//
// Style.
//

const Test = tiwi.div`
  audience-test
  grid
  size-full
  place-content-center
  gap-3
  text-center
  audience-bright
  text-primary
`

const Metric = tiwi.p`
  text-[17cqw]
  leading-none
  font-[670]
  tracking-[-0.056em]
`

const Note = tiwi.p`
  font-mono
  text-code-sm
  font-medium
  tracking-[0.09em]
  uppercase
`

const Canvas = tiwi.div`
  audience-code
  grid
  size-full
  place-items-center
`

const Editor = tiwi.div`
  w-[85%]
  overflow-hidden
  rounded-3xl
  bg-surface-1
  shadow-window
`

const FileName = tiwi.div`
  flex
  items-center
  gap-3
  bg-fill-1
  px-5
  py-3
  font-mono
  text-code-sm
`

const Example = tiwi.pre`
  p-[6cqw]
  text-[clamp(12px,4.4cqw,20px)]
  leading-[1.7]
`

const Tag = tiwi.span`
  [color:var(--color-syntax-tag)]
`

const Attribute = tiwi.span`
  [color:var(--color-syntax-attribute)]
`

const Value = tiwi.span`
  [color:var(--color-syntax-string)]
`

const Session = tiwi.div`
  audience-session
  grid
  size-full
  content-center
  justify-items-center
  gap-7
  py-8
`

const Request = tiwi.p`
  flex
  max-w-[88%]
  items-center
  gap-3
  rounded-4xl
  bg-surface-1
  px-5
  py-4
  text-[clamp(15px,3.3cqw,21px)]
  font-semibold
  tracking-tight
  shadow-xl
`

const Timeline = tiwi.ol`
  relative
  grid
  w-[96%]
  grid-cols-3
  before:absolute
  before:inset-x-[16.67%]
  before:top-6
  before:border-t-2
  before:border-dashed
  before:border-line-3
`

const Event = tiwi.li`
  z-10
  flex
  flex-col
  items-center
  gap-1
  text-center
  text-[clamp(13px,2.7cqw,17px)]
  font-semibold
`

const Pin = tiwi.span`
  mb-3
  grid
  size-12
  place-items-center
  rounded-full
  bg-surface-1
  shadow-md
  ${{
    restore: `
      bg-accent
      audience-bright
      text-primary
    `,
  }}
`

const Time = tiwi.span`
  font-mono
  text-code-xs
  text-secondary
`

//
// Component.
//

const Developers: FC = () => {
  const t = useTranslations()

  return (
    <AudiencePage audience="developers" hero={<DeveloperHero />} heading="dev.features" details={DETAILS}>
      <AudienceFeature
        title="dev.update.title"
        body="dev.update.body"
        isWide
        links={[
          { href: '/rfds/D18', label: 'dev.source.link' },
          { href: '/rfds/D141', label: 'dev.update.link' },
        ]}
      >
        <Test>
          <Metric>{t('dev.update.metric')}</Metric>
          <Note>{t('dev.update.test')}</Note>
        </Test>
      </AudienceFeature>

      <AudienceFeature
        title="dev.home.title"
        body="dev.home.body"
        links={[{ href: '/rfds/D25', label: 'dev.home.link' }]}
      >
        <HomeFolders showsPaths />
      </AudienceFeature>

      <AudienceFeature
        title="dev.kit.title"
        body="dev.kit.body"
        links={[{ href: '/rfds/D58', label: 'dev.kit.link' }]}
      >
        <Canvas>
          <Editor dir="ltr">
            <FileName><AudienceIcon name="code" size={17} />restore.tsx</FileName>
            <Example>
              <code>
                <Tag>&lt;Button</Tag>{'\n  '}
                <Attribute>variant</Attribute>=<Value>"primary"</Value>{'\n  '}
                <Attribute>onPress</Attribute>={'{restore}'}{'\n'}
                <Tag>&gt;</Tag>{'\n  '}
                <Tag>&lt;Tr&gt;</Tag>{t('dev.kit.restore')}<Tag>&lt;/Tr&gt;</Tag>{'\n'}
                <Tag>&lt;/Button&gt;</Tag>
              </code>
            </Example>
          </Editor>
        </Canvas>
      </AudienceFeature>

      <AudienceFeature
        title="dev.agent.title"
        body="dev.agent.body"
        isWide
        links={[
          { href: '/rfds/D38', label: 'dev.agent.link' },
          { href: '/rfds/D115', label: 'dev.snapshot.link' },
          { href: '/rfds/D437', label: 'dev.consent.link' },
        ]}
      >
        <Session>
          <Note>{t('dev.agent.example')}</Note>
          <Request><AudienceIcon name="folder" />{t('dev.agent.ask')}</Request>
          <Timeline>
            {EVENTS.map(event => (
              <Event key={event.time}>
                <Pin $restore={event.icon === 'history'}><AudienceIcon name={event.icon} /></Pin>
                <Time>{event.time}</Time>
                {t(event.label)}
              </Event>
            ))}
          </Timeline>
        </Session>
      </AudienceFeature>
    </AudiencePage>
  )
}

export const Route = createFileRoute('/for/developers')({
  head: ({ match }) => audienceHead('developers', 'dev.lead', match.pathname),
  component: Developers,
})
