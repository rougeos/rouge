import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { HomeIcon } from './homeIcon'

//
// Props.
//

interface DesktopBarProps {
  readonly app: string
  readonly isRecording?: boolean
}

//
// Style.
//

const Bar = tiwi.div`
  flex
  min-w-0
  items-center
  gap-3
  bg-[light-dark(#fffcf3ed,#191516ee)]
  px-4
  py-2
  text-[11px]
  font-medium
  leading-none
  text-primary
  sm:gap-5
  sm:px-6
  sm:text-xs
`

const Menu = tiwi.span`
  hidden
  sm:block
`

const Clock = tiwi.span`
  whitespace-nowrap
`

const Status = tiwi.span`
  ms-auto
  flex
  items-center
  gap-1
  text-base
`

const Indicators = tiwi.svg`
  h-4
  w-[52px]
  fill-none
  stroke-current
`

const Dot = tiwi.span`
  me-2
  size-2.5
  rounded-full
  bg-orange-500
`

//
// Component.
//

export const DesktopBar: FC<DesktopBarProps> = props => {
  const { app, isRecording } = props
  const t = useTranslations()

  return (
    <Bar aria-hidden="true">
      <strong>{app}</strong>
      <span>{t('home.menu.file')}</span>
      <span>{t('home.menu.edit')}</span>
      <Menu>{t('home.menu.view')}</Menu>
      <Menu>{t('home.menu.window')}</Menu>
      <Menu>{t('home.menu.help')}</Menu>
      <Status>
        {isRecording && <><HomeIcon name="mic" /><Dot /></>}
        <Indicators viewBox="0 0 52 16" strokeWidth="1.4" strokeLinecap="round">
          <path d="M1 5Q9 -2 17 5M4 8Q9 3 14 8M7 11Q9 9 11 11M9 13h.1" />
          <rect x="28" y="3" width="20" height="10" rx="2.5" />
          <rect x="30" y="5" width="14" height="6" rx="1" fill="currentColor" stroke="none" />
          <path d="M50 7v2" />
        </Indicators>
      </Status>
      <Clock>{t('home.menu.clock')}</Clock>
    </Bar>
  )
}
