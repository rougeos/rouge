import type { FC, ReactNode } from 'react'
import tiwi from 'tiwi'
import type { AudienceId } from '../../brand'
import { AudienceSwitcher } from './audienceSwitcher'
import { AudienceHero } from './audienceHero'
import { FactMatrix } from './factMatrix'
import { AudienceClosing } from './audienceClosing'
import { Chapter } from './chapter'

//
// Props.
//

interface AudienceShellProps {
  readonly audience: AudienceId
  readonly hero: ReactNode
  readonly children: ReactNode
}

//
// Style.
//

const Page = tiwi.article`
  audience-v2
`

const Intro = tiwi.header`
  av-hero
`

//
// Component.
//

export const AudienceShell: FC<AudienceShellProps> = props => {
  const { audience, hero, children } = props

  return (
    <Page data-audience={audience}>
      <Intro>
        <AudienceSwitcher audience={audience} />
        <AudienceHero audience={audience}>{hero}</AudienceHero>
      </Intro>
      {children}
      <FactMatrix audience={audience} />
      {audience === 'windows-switchers' ? (
        <Chapter name="windows-switchers.pc" layout="masthead" canvas="stone" />
      ) : undefined}
      <AudienceClosing audience={audience} />
    </Page>
  )
}
