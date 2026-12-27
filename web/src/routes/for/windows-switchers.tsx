import type { FC } from 'react'
import { createFileRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { AudienceFeature } from '../../components/audience/audienceFeature'
import { AudienceIcon } from '../../components/audience/audienceIcon'
import { AudiencePage } from '../../components/audience/audiencePage'
import { HomeFolders } from '../../components/audience/homeFolders'
import { PcHero } from '../../components/audience/pcHero'
import { useTranslations } from '../../i18n'
import { audienceHead } from '../../lib/audienceHead'

//
// Constants.
//

const DETAILS = [
  { icon: 'home', title: 'pc.setup', body: 'pc.setup.body' },
  { icon: 'account', title: 'pc.account', body: 'pc.account.body' },
  { icon: 'desktop', title: 'pc.ads', body: 'pc.ads.body' },
  { icon: 'disk', title: 'audience.usb', body: 'audience.usb.body' },
  { icon: 'photo', title: 'pc.apps', body: 'pc.apps.body' },
  { icon: 'heart', title: 'pc.free', body: 'pc.free.body' },
] as const

const GUARANTEES = [
  { icon: 'exit', label: 'pc.guarantees.exit' },
  { icon: 'windows', label: 'pc.guarantees.start' },
  { icon: 'desktop', label: 'pc.guarantees.priority' },
  { icon: 'camera', label: 'pc.guarantees.camera' },
  { icon: 'info', label: 'pc.guarantees.use' },
] as const

//
// Style.
//

const Versions = tiwi.div`
  audience-versions
  relative
  isolate
  grid
  size-full
  place-items-center
  overflow-hidden
`

const Version = tiwi.div`
  absolute
  grid
  aspect-[1.48]
  w-[50%]
  max-w-[222px]
  place-items-center
  rounded-[4cqw]
  bg-surface-1
  shadow-floating
  ${{
    current: `
      start-[10%]
      top-[10%]
      -rotate-6
    `,
    next: `
      end-[10%]
      bottom-[10%]
      rotate-6
    `,
  }}
`

const Screen = tiwi.div`
  audience-version
  flex
  size-[93%]
  flex-col
  items-center
  justify-center
  gap-[2cqw]
  rounded-[3cqw]
  font-semibold
  tracking-[-0.02em]
  text-[clamp(14px,3.3cqw,22px)]
  [&>svg]:size-[9cqw]
`

const Rules = tiwi.ul`
  audience-rules
  grid
  size-full
  content-center
  gap-5
  px-[8cqw]
  py-8
`

const Rule = tiwi.li`
  flex
  items-center
  gap-4
  text-[clamp(15px,2.8cqw,18px)]
  leading-[1.36]
  font-medium
  tracking-[-0.016em]
`

const Badge = tiwi.span`
  grid
  size-10
  shrink-0
  place-items-center
  rounded-full
  bg-surface-1
  shadow-sm
`

const Board = tiwi.div`
  audience-board
  grid
  size-full
  place-items-center
`

const Pins = tiwi.div`
  audience-pins
  grid
  aspect-square
  w-[52%]
  max-w-[238px]
  place-items-center
  rounded-[9%]
`

const Chip = tiwi.div`
  audience-chip
  grid
  size-[88%]
  place-content-center
  justify-items-center
  gap-[3cqw]
  rounded-[11%]
  font-mono
  text-[clamp(20px,5cqw,30px)]
  font-medium
  audience-bright
  text-primary
  [&>svg]:size-[10cqw]
`

//
// Component.
//

const WindowsSwitchers: FC = () => {
  const t = useTranslations()

  return (
    <AudiencePage audience="windows" hero={<PcHero />} heading="pc.features" details={DETAILS}>
      <AudienceFeature
        title="pc.wait.title"
        body="pc.wait.body"
        links={[{ href: '/guide', label: 'home.cta.guide' }]}
      >
        <Versions>
          <Version $current>
            <Screen><AudienceIcon name="desktop" />{t('pc.wait.now')}</Screen>
          </Version>
          <Version $next>
            <Screen><AudienceIcon name="update" />{t('pc.wait.next')}</Screen>
          </Version>
        </Versions>
      </AudienceFeature>

      <AudienceFeature title="pc.folders.title" body="pc.folders.body" isWide>
        <HomeFolders />
      </AudienceFeature>

      <AudienceFeature title="pc.guarantees.title" body="pc.guarantees.body" isWide>
        <Rules>
          {GUARANTEES.map(rule => (
            <Rule key={rule.label}>
              <Badge><AudienceIcon name={rule.icon} size={21} /></Badge>
              {t(rule.label)}
            </Rule>
          ))}
        </Rules>
      </AudienceFeature>

      <AudienceFeature
        title="pc.hardware.title"
        body="pc.hardware.body"
        links={[{ href: '/rfds/D188', label: 'pc.hardware.link' }]}
      >
        <Board>
          <Pins>
            <Chip><AudienceIcon name="lock" />{t('pc.hardware.chip')}</Chip>
          </Pins>
        </Board>
      </AudienceFeature>
    </AudiencePage>
  )
}

export const Route = createFileRoute('/for/windows-switchers')({
  head: ({ match }) => audienceHead('windows', 'pc.lead', match.pathname),
  component: WindowsSwitchers,
})
