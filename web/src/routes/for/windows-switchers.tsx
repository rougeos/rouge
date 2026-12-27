import type { FC } from 'react'
import { createFileRoute } from '@tanstack/react-router'
import { AudienceShell } from '../../components/audience/audienceShell'
import { Chapter } from '../../components/audience/chapter'
import { audienceHead } from '../../components/audience/audienceHead'
import { LauncherHero } from '../../components/audience/windows/launcherHero'
import { OfflineSetup } from '../../components/audience/windows/offlineSetup'
import { LidScene } from '../../components/audience/windows/lidScene'
import { QuietUpdate } from '../../components/audience/windows/quietUpdate'
import { SafetyCards } from '../../components/audience/windows/safetyCards'

//
// Component.
//

const WindowsSwitchers: FC = () => (
  <AudienceShell audience="windows-switchers" hero={<LauncherHero />}>
    <Chapter name="windows-switchers.one" layout="rail" canvas="stone">
      <OfflineSetup />
    </Chapter>
    <Chapter name="windows-switchers.two" layout="masthead" canvas="obsidian">
      <LidScene />
    </Chapter>
    <Chapter name="windows-switchers.three" layout="centered" canvas="paper">
      <QuietUpdate />
    </Chapter>
    <Chapter name="windows-switchers.four" layout="masthead" canvas="stone">
      <SafetyCards />
    </Chapter>
  </AudienceShell>
)

export const Route = createFileRoute('/for/windows-switchers')({
  head: () => audienceHead('windows-switchers'),
  component: WindowsSwitchers,
})
