import type { FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import type { AgentStatus, Page } from './demo'
import { SiteIcon } from './siteIcon'

//
// Props.
//

interface AgentPanelProps {
  readonly page: Page
  readonly status: AgentStatus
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
const Name = tiwi.span`cx-tab-name`
const Mark = tiwi.span`cx-mark`
const Conversation = tiwi.div`cx-conversation`
const Permission = tiwi.div`cx-permission`
const Toggle = tiwi(Button)`cx-stop`

//
// Component.
//

export const AgentPanel: FC<AgentPanelProps> = props => {
  const { page, status, onVisit, onCollapse, onToggle } = props
  const t = useTranslations()
  const isStopped = status === 'stopped'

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
            <Name>{t(`cosmos.agents.${tab}`)}</Name>
            {tab === 'timetable' && !isStopped && <Mark data-mark={status}>{t(`demo.${status}`)}</Mark>}
          </Tab>
        ))}
      </Paired>
      <Conversation>
        <strong>{t('cosmos.agents.you')}</strong>
        <p>{t('cosmos.agents.question')}</p>
        <strong>{t('cosmos.agents.agent')}</strong>
        <p aria-live="polite">
          {status === 'working'
            ? t('demo.working')
            : t('cosmos.agents.answer').split(/(\d{2}:\d{2})/).map((part, index) =>
                index % 2 ? <b key={index}>{part}</b> : part,
              )}
        </p>
      </Conversation>
      <Permission>
        <span aria-live="polite">{t(isStopped ? 'demo.stopped' : 'cosmos.agents.status')}</span>
        <Toggle onClick={onToggle}>{t(isStopped ? 'demo.again' : 'cosmos.agents.stop')}</Toggle>
      </Permission>
    </Panel>
  )
}
