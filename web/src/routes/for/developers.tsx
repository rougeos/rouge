import type { FC } from 'react'
import { createFileRoute } from '@tanstack/react-router'
import { AudienceShell } from '../../components/audience/audienceShell'
import { Chapter } from '../../components/audience/chapter'
import { audienceHead } from '../../components/audience/audienceHead'
import { WorkbenchTerminals } from '../../components/audience/developers/workbenchTerminals'
import { AgentRewind } from '../../components/audience/developers/agentRewind'
import { WorkbenchList } from '../../components/audience/developers/workbenchList'
import { AgentPermission } from '../../components/audience/developers/agentPermission'
import { BuildLedger } from '../../components/audience/developers/buildLedger'
import { ToolLine } from '../../components/audience/developers/toolLine'

//
// Component.
//

const Developers: FC = () => (
  <AudienceShell audience="developers" hero={<WorkbenchTerminals />}>
    <Chapter name="developers.one" layout="masthead" canvas="obsidian">
      <AgentRewind />
    </Chapter>
    <Chapter name="developers.two" layout="rail" canvas="paper">
      <WorkbenchList />
    </Chapter>
    <Chapter name="developers.three" layout="centered" canvas="stone" detail={<ToolLine />}>
      <AgentPermission />
    </Chapter>
    <Chapter name="developers.four" layout="masthead" canvas="paper">
      <BuildLedger />
    </Chapter>
  </AudienceShell>
)

export const Route = createFileRoute('/for/developers')({
  head: () => audienceHead('developers'),
  component: Developers,
})
