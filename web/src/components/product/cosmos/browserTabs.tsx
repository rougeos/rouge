import { useRef, type FC, type ReactNode } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import { PROFILES, type AgentStatus, type Page, type Position, type Profile, type Scene, type Tab } from './demo'
import { SiteIcon } from './siteIcon'

//
// Props.
//

interface BrowserTabsProps {
  readonly scene: Scene | 'swipe'
  readonly profile: Profile
  readonly page: Page
  readonly position?: Position
  readonly agentStatus?: AgentStatus
  readonly children?: ReactNode
  readonly onVisit?: (page: Page) => void
  readonly onHome?: () => void
  readonly onProfile?: (profile: Profile) => void
}

//
// Style.
//

const Strip = tiwi.div`cx-strip`
const Top = tiwi.div`cx-strip-top`
const Lights = tiwi.div`cx-lights`
const Group = tiwi.div`cx-group`
const Label = tiwi.div`cx-group-label`
const Row = tiwi.div`cx-row`
const Item = tiwi(Button)`cx-tab`
const Name = tiwi.span`cx-tab-name`
const Home = tiwi(Button)`cx-home`
const Mark = tiwi.span`cx-mark`

//
// Component.
//

export const BrowserTabs: FC<BrowserTabsProps> = props => {
  const { scene, profile, page, position = 'left', agentStatus, children, onVisit, onHome, onProfile } = props
  const t = useTranslations()
  const start = useRef(0)
  const distance = useRef<number | undefined>(0)
  const lastWheel = useRef(0)
  const isTop = position === 'top'
  const isMatrix = scene === 'matrix'

  const swipe = (amount: number) => {
    if (isTop || !onProfile || Math.abs(amount) < 56) {
      return
    }
    const profiles: Profile[] = ['work', 'personal', 'studio']
    const direction = document.dir === 'rtl' ? -1 : 1
    const next = profiles[profiles.indexOf(profile) + Math.sign(amount) * direction]
    if (next) {
      onProfile(next)
    }
  }

  const rows = (group: 'favorites' | 'today'): readonly Tab[] => {
    if (isMatrix) {
      return ['kettle', 'mail']
    }
    if (isTop && profile === 'personal') {
      return ['kettle', 'timetable', 'booking', 'tides', 'bikes']
    }
    return PROFILES[profile][group]
  }

  return (
    <Strip
      data-position={position}
      onTouchStart={event => { start.current = event.touches[0].clientX }}
      onTouchEnd={event => swipe(start.current - event.changedTouches[0].clientX)}
      onWheel={event => {
        if (Math.abs(event.deltaX) > Math.abs(event.deltaY)) {
          if (event.timeStamp - lastWheel.current > 200) {
            distance.current = 0
          }
          lastWheel.current = event.timeStamp
          if (distance.current !== undefined) {
            distance.current += event.deltaX
            if (Math.abs(distance.current) >= 56) {
              swipe(distance.current)
              distance.current = undefined
            }
          }
        }
      }}
    >
      <Top>
        {scene === 'swipe' ? (
          <>
            <ProductGlyph name={profile === 'work' ? 'work' : 'personal'} size={16} />
            {t(`demo.${profile}`)}
          </>
        ) : (
          <Lights aria-hidden="true">
            <span /><span /><span />
            {!isMatrix && <ProductGlyph name="sidebar" size={16} />}
          </Lights>
        )}
        {children}
      </Top>
      {(['favorites', 'today'] as const).map(group => {
        if (group === 'today' && (isMatrix || (isTop && profile === 'personal'))) {
          return undefined
        }
        return (
          <Group key={group}>
            {!isTop && !isMatrix && <Label>{t(`demo.${group}`)}</Label>}
            {rows(group).map(tab => {
              const isActive = page === tab || (tab === 'kettle' && (page === 'rye' || page === 'sourdough'))
              const isLive = (scene === 'hero' && profile === 'personal' && tab === 'kettle')
                || ((scene === 'hero' || scene === 'agents') && (tab === 'timetable' || tab === 'booking'))
                || (scene === 'return' && (tab === 'mail' || tab === 'kettle'))
              const mark = tab === 'timetable' && agentStatus !== 'stopped' ? agentStatus : undefined
              return (
                <Row key={tab} data-tab={tab} data-active={isActive}>
                  <Item
                    disabled={!isLive}
                    aria-label={mark ? undefined : t(`demo.${tab}`)}
                    title={t(`demo.${tab}`)}
                    aria-pressed={isLive ? isActive : undefined}
                    onClick={isLive ? () => onVisit?.(tab) : undefined}
                  >
                    <SiteIcon tab={tab} />
                    <Name>{t(`demo.${tab}`)}</Name>
                    {mark && <Mark data-mark={mark}>{t(`demo.${mark}`)}</Mark>}
                  </Item>
                  {tab === 'kettle' && onHome && (
                    <Home aria-label={t('demo.front')} title={t('demo.front')} onClick={onHome}>
                      <ProductGlyph name="personal" size={14} />
                      <span>{t('demo.front')}</span>
                    </Home>
                  )}
                </Row>
              )
            })}
          </Group>
        )
      })}
    </Strip>
  )
}
