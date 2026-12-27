import type { FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import type { Page } from './demo'
import { SiteIcon } from './siteIcon'

//
// Props.
//

interface AgentPanelProps {
  readonly page: Page
  readonly isWorking: boolean
  readonly onVisit: (page: Page) => void
  readonly onCollapse: () => void
  readonly onToggle: () => void
}

//
// Style.
//

const Panel = tiwi.aside`cx-panel`
const Header = tiwi.div`cx-panel-title`
const Collapse = tiwi(Button)`cx-tool`
const Paired = tiwi.div`cx-paired`
const Tab = tiwi(Button)`cx-pair`
const Mark = tiwi.span`cx-mark`
const Conversation = tiwi.div`cx-conversation`
const Permission = tiwi.div`cx-permission`
const Toggle = tiwi(Button)`cx-stop`

//
// Component.
//

export const AgentPanel: FC<AgentPanelProps> = props => {
  const { page, isWorking, onVisit, onCollapse, onToggle } = props
  const t = useTranslations()

  return (
    <Panel aria-label={t('cosmos.agents.agent')}>
      <Header>
        {t('cosmos.agents.agent')}
        <Collapse aria-label={t('demo.collapse')} title={t('demo.collapse')} onClick={onCollapse}>
          <ProductGlyph name="split" size={16} />
        </Collapse>
      </Header>
      <Paired role="group" aria-label={t('cosmos.agents.paired')}>
        {(['timetable', 'booking'] as const).map(tab => (
          <Tab key={tab} aria-pressed={page === tab} onClick={() => onVisit(tab)}>
            <SiteIcon tab={tab} />
            {t(`cosmos.agents.${tab}`)}
            {tab === 'booking' ? <Mark data-mark="ready">{t('demo.ready')}</Mark>
              : isWorking && <Mark data-mark="working">{t('demo.working')}</Mark>}
          </Tab>
        ))}
      </Paired>
      <Conversation>
        <strong>{t('cosmos.agents.you')}</strong>
        <p>{t('cosmos.agents.question')}</p>
        <strong>{t('cosmos.agents.agent')}</strong>
        <p>{t('cosmos.agents.answer')}</p>
      </Conversation>
      <Permission>
        <span aria-live="polite">{t(isWorking ? 'cosmos.agents.status' : 'demo.stopped')}</span>
        <Toggle onClick={onToggle}>{t(isWorking ? 'cosmos.agents.stop' : 'demo.again')}</Toggle>
      </Permission>
    </Panel>
  )
}
