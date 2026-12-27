import { useLayoutEffect, useRef, useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import { AgentPanel } from './agentPanel'
import { BrowserTabs } from './browserTabs'
import { CommandPalette } from './commandPalette'
import { ADDRESSES, PROFILES, type Command, type Page, type Position, type Profile, type Scene } from './demo'
import { SamplePage } from './samplePage'

//
// Props.
//

interface CosmosWindowProps {
  readonly scene: Scene
  readonly position?: Position
  readonly command?: Command
  readonly profile?: Profile
  readonly onProfile?: (profile: Profile) => void
}

//
// Style.
//

const Frame = tiwi.div`cx-window`
const Content = tiwi.div`cx-content`
const Toolbar = tiwi.div`cx-toolbar`
const Navigation = tiwi.div`cx-nav`
const Tool = tiwi(Button)`cx-tool`
const Launcher = tiwi(Button)`cx-launcher`
const Address = tiwi.div`
  cx-field
  cx-mono
`
const Card = tiwi.div`cx-page`
const Crop = tiwi.img`
  cx-crop
  object-cover
`
const Popover = tiwi.div`cx-popover`
const Url = tiwi.div`cx-mono`
const Result = tiwi(Button)`cx-result`
const Expand = tiwi(Button)`cx-expand`

//
// Component.
//

export const CosmosWindow: FC<CosmosWindowProps> = props => {
  const { scene, position = 'left', command = 'bar', profile = 'personal', onProfile } = props
  const t = useTranslations()
  const isMatrix = scene === 'matrix'
  const isAgent = scene === 'agents'
  const hasBar = command === 'bar'
  const [isWorking, setIsWorking] = useState(isAgent)
  const [isExpanded, setIsExpanded] = useState(isAgent)
  const [isOpen, setIsOpen] = useState(!hasBar || scene === 'save' || scene === 'wander')
  const [history, setHistory] = useState<Page[]>(() => {
    if (scene === 'wander' || scene === 'return') {
      return ['kettle', 'sourdough', 'rye']
    }
    return [isAgent ? 'timetable' : PROFILES[profile].start]
  })
  const [index, setIndex] = useState(history.length - 1)
  const [isReturning, setIsReturning] = useState(scene === 'return')
  const [tab, setTab] = useState<Page>()
  const [isScrolling, setIsScrolling] = useState(false)
  const card = useRef<HTMLDivElement>(null)
  const scroll = useRef<Partial<Record<Page, number>>>({})
  const page = profile === 'personal' ? (isReturning ? 'mail' : tab ?? history[index]) : PROFILES[profile].start
  const [host, path] = ADDRESSES[page].split('/')

  useLayoutEffect(() => {
    if (!isReturning) {
      return
    }
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) {
      setIsReturning(false)
      return
    }
    const timer = window.setTimeout(() => setIsReturning(false), 900)
    return () => clearTimeout(timer)
  }, [isReturning])

  useLayoutEffect(() => {
    if (scene === 'hero') {
      setIsOpen(!hasBar)
    }
  }, [position, scene, hasBar])

  useLayoutEffect(() => {
    const node = card.current
    if (node) {
      // Return below the masthead, preserving later visits at the reader's own offset.
      const saved = scene === 'return' && page === 'rye' ? (node.clientWidth < 320 ? 176 : 96) : 0
      node.scrollTop = scroll.current[page] ?? saved
    }
  }, [page, scene])

  const visit = (next: Page) => {
    setIsReturning(false)
    setIsOpen(false)
    if (profile !== 'personal') {
      return
    }
    if (next === 'kettle') {
      setTab(undefined)
    } else if (next === 'rye' || next === 'sourdough') {
      setTab(undefined)
      setHistory(history.slice(0, index + 1).concat(next))
      setIndex(index + 1)
    } else {
      setTab(next)
    }
  }

  const navigate = (next: number) => {
    setIsOpen(false)
    setTab(undefined)
    setIndex(next)
  }

  const navigation = (
    <Navigation>
      <Tool aria-label={t('demo.back')} title={t('demo.back')} disabled={profile !== 'personal' || index === 0 || !!tab}
        onClick={() => navigate(index - 1)}>
        <ProductGlyph name="back" size={16} />
      </Tool>
      <Tool aria-label={t('demo.forward')} title={t('demo.forward')} disabled={profile !== 'personal' || index === history.length - 1 || !!tab}
        onClick={() => navigate(index + 1)}>
        <ProductGlyph name="next" size={16} />
      </Tool>
      {!hasBar && (
        <Launcher aria-label={t('demo.palette')} aria-expanded={isOpen} onClick={() => setIsOpen(!isOpen)}>
          <kbd>⌘L</kbd>
        </Launcher>
      )}
    </Navigation>
  )

  return (
    <Frame
      data-scene={scene}
      data-position={position}
      data-command={command}
      data-current={page}
      data-expanded={isExpanded}
      inert={isMatrix}
      onKeyDown={event => {
        if (event.key === 'Escape') {
          setIsOpen(false)
        }
      }}
    >
      <BrowserTabs
        key={profile + position + command}
        scene={scene}
        profile={profile}
        page={page}
        position={position}
        isWorking={isWorking}
        onVisit={visit}
        onHome={scene === 'return' ? () => {
          setIsReturning(false)
          setHistory(history.slice(0, index + 1).concat('kettle'))
          navigate(index + 1)
        } : undefined}
        onProfile={onProfile}
      >
        {!hasBar && navigation}
      </BrowserTabs>
      <Content>
        {hasBar && (
          <Toolbar>
            {navigation}
            <Address dir="ltr">
              <ProductGlyph name="lock" size={14} />
              <span>{isMatrix ? 'kettlecrumb' : host}</span>
              {path && <span>/{path}</span>}
            </Address>
          </Toolbar>
        )}
        <Card
          ref={card}
          data-scrolling={isScrolling}
          onScroll={event => {
            scroll.current[page] = event.currentTarget.scrollTop
            setIsScrolling(true)
          }}
          onScrollEnd={() => setIsScrolling(false)}
        >
          {isMatrix ? (
            <Crop src="/cosmos/kettle-crumb.webp" width={1280} height={720} loading="lazy" alt="" />
          ) : <SamplePage key={page} page={page} isHero={scene === 'hero'} onVisit={visit} />}
        </Card>
      </Content>
      {isOpen && !hasBar && <CommandPalette profile={profile} isMatrix={isMatrix} onVisit={visit} />}
      {isOpen && scene === 'save' && (
        <Popover tabIndex={0} data-popup="saved">
          <strong><ProductGlyph name="check" size={16} />{t('demo.saved')}</strong>
          <span>{t('demo.address')}</span>
          <Url>{ADDRESSES.kettle}</Url>
        </Popover>
      )}
      {isOpen && scene === 'wander' && (
        <Popover data-popup="history">
          {(['rye', 'sourdough', 'front'] as const).map((item, offset) => (
            <Result key={item} onClick={() => navigate(2 - offset)}>
              {offset === 0 && <ProductGlyph name="check" size={16} />}{t(`demo.${item}`)}
            </Result>
          ))}
        </Popover>
      )}
      {isExpanded && (
        <AgentPanel
          page={page}
          isWorking={isWorking}
          onVisit={visit}
          onCollapse={() => setIsExpanded(false)}
          onToggle={() => setIsWorking(!isWorking)}
        />
      )}
      {isAgent && !isExpanded && (
        <Expand aria-label={t('demo.expand')} title={t('demo.expand')} onClick={() => setIsExpanded(true)}>
          <ProductGlyph name="split" size={16} />
        </Expand>
      )}
    </Frame>
  )
}
