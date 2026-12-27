import type { FC } from 'react'
import { createFileRoute } from '@tanstack/react-router'
import { AudienceShell } from '../../components/audience/audienceShell'
import { Chapter } from '../../components/audience/chapter'
import { audienceHead } from '../../components/audience/audienceHead'
import { SpaceHero } from '../../components/audience/apple/spaceHero'
import { LeasePeek } from '../../components/audience/apple/leasePeek'
import { PhotoWall } from '../../components/audience/apple/photoWall'
import { ToastRewind } from '../../components/audience/apple/toastRewind'
import { Invitation } from '../../components/audience/apple/invitation'
import { ZoomMenu } from '../../components/audience/apple/zoomMenu'

//
// Component.
//

const AppleFans: FC = () => (
  <AudienceShell audience="apple-fans" hero={<SpaceHero />}>
    <Chapter name="apple-fans.one" layout="rail" canvas="stone">
      <LeasePeek />
    </Chapter>
    <Chapter name="apple-fans.two" layout="centered" canvas="paper" detail={<ZoomMenu />}>
      <PhotoWall />
    </Chapter>
    <Chapter name="apple-fans.three" layout="masthead" canvas="obsidian">
      <ToastRewind />
    </Chapter>
    <Chapter name="apple-fans.four" layout="rail" canvas="paper">
      <Invitation />
    </Chapter>
  </AudienceShell>
)

export const Route = createFileRoute('/for/apple-fans')({
  head: () => audienceHead('apple-fans'),
  component: AppleFans,
})
