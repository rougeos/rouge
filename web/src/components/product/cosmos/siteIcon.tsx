import type { FC } from 'react'
import tiwi from 'tiwi'
import type { Tab } from './demo'

//
// Constants.
//

const PATHS = {
  mail: 'M2 5h16v11H2z M2 5l8 6 8-6',
  calendar: 'M3 4h14v13H3z M6 2v4m8-4v4M3 8h14m-11 3h2m3 0h2m-7 3h2',
  tides: 'M2 8q2-3 5 0t5 0 6 0M2 13q2-3 5 0t5 0 6 0',
  bikes: 'M8 13a3.5 3.5 0 1 1-7 0 3.5 3.5 0 1 1 7 0Zm11 0a3.5 3.5 0 1 1-7 0 3.5 3.5 0 1 1 7 0ZM4 13l4-7 5 1-4 6H4zm5 0L6 5H4m12 8-4-10h3',
  document: 'M4 2h8l4 4v12H4z M11 2v5h5M7 10h6m-6 4h5',
}

//
// Props.
//

interface SiteIconProps {
  readonly tab: Tab
}

//
// Style.
//

const Icon = tiwi.span`cx-favicon`
const Symbol = tiwi.svg`shrink-0`

//
// Component.
//

export const SiteIcon: FC<SiteIconProps> = props => {
  const { tab } = props
  const isFerry = tab === 'skerry' || tab === 'timetable'
  const path = isFerry ? 'tides' : tab === 'booking' ? 'mail' : tab

  return (
    <Icon aria-hidden="true" data-site={isFerry ? 'skerry' : tab}>
      {tab === 'kettle' ? 'K' : (
        <Symbol width="16" height="16" viewBox={isFerry ? '-3 -3 26 26' : '0 0 20 20'}
          stroke="currentColor" strokeWidth="1.6" fill="none" strokeLinecap="round" strokeLinejoin="round">
          <path d={path in PATHS ? PATHS[path as keyof typeof PATHS] : PATHS.document} />
        </Symbol>
      )}
    </Icon>
  )
}
