import { useState } from 'react'
import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { GuideIcon } from './guideIcon'
import { SafetyScreen } from './safetyScreen'

//
// Constants.
//

const EVENTS = [
  { id: 'frozen', icon: 'expand' },
  { id: 'mic', icon: 'mic' },
  { id: 'login', icon: 'updates' },
  { id: 'drive', icon: 'drive' },
  { id: 'hung', icon: 'move' },
] as const

//
// Style.
//

const Console = tiwi.div`
  grid
  items-center
  gap-5
  lg:grid-cols-[minmax(270px,1fr)_2.3fr]
  lg:gap-10
`

const Choices = tiwi.div`
  flex
  flex-wrap
  gap-1.5
  sm:gap-2
  lg:flex-col
`

const Trigger = tiwi.button`
  guide-action
  gap-2
  bg-fill-1
  px-3
  text-start
  font-medium
  hover:bg-fill-2
  aria-pressed:guide-primary
  sm:gap-3
  lg:min-h-16
  lg:justify-start
  lg:px-5
  lg:text-base
`

//
// Component.
//

export const SafetyDemo: FC = () => {
  const t = useTranslations()
  const [event, setEvent] = useState<(typeof EVENTS)[number]>(EVENTS[0])

  return (
    <Console>
      <Choices role="group" aria-label={t('safety.choose')}>
        {EVENTS.map(item => (
          <Trigger
            key={item.id}
            aria-pressed={item === event}
            onClick={() => setEvent(item)}
          >
            <GuideIcon name={item.icon} size={21} />
            {t(`safety.${item.id}`)}
          </Trigger>
        ))}
      </Choices>
      <SafetyScreen key={event.id} scenario={event.id} icon={event.icon} />
    </Console>
  )
}
