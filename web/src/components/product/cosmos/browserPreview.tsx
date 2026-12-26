import { useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import { Collapsible } from '@base-ui/react/collapsible'
import { Toggle } from '@base-ui/react/toggle'
import { ToggleGroup } from '@base-ui/react/toggle-group'
import tiwi from 'tiwi'
import { BRAND } from '../../../brand'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import { PreviewAddress } from './previewAddress'
import { PreviewPage, type PageId } from './previewPage'
import { TabIcon } from './tabIcon'

//
// Constants.
//

export const SPACES = ['work', 'research', 'personal'] as const
type Space = (typeof SPACES)[number]

const PAGES: Record<Space, readonly PageId[]> = {
  work: ['mountain', 'notes', 'prism', 'code'],
  research: ['code', 'prism', 'notes'],
  personal: ['prism', 'mountain', 'notes'],
}

//
// Style.
//

const Demo = tiwi.figure`
  relative
  cosmos-horizon
  mx-auto
  mt-8
  w-full
  max-w-5xl
  sm:mt-9
`

const Modes = tiwi(ToggleGroup)`
  mb-4
  inline-flex
  rounded-full
  bg-[light-dark(#e4ebffed,#151c44eb)]
  shadow-[inset_0_0_0_1px_#c0d6ff33,0_2px_10px_#00074022]
  p-1
  backdrop-blur-md
`

const Mode = tiwi(Toggle)`
  inline-flex
  min-h-10
  items-center
  justify-center
  gap-2
  rounded-full
  px-3
  text-xs
  font-semibold
  transition-colors
  data-[pressed]:bg-white
  data-[pressed]:text-[#151a30]
  data-[pressed]:shadow-[0_2px_6px_#04103733]
  sm:px-5
  sm:text-sm
`

const Window = tiwi.div`
  cosmos-window
  relative
  rounded-window
  p-1.5
  text-start
  sm:p-2.5
`

const Tools = tiwi.div`
  relative
  z-10
  flex
  h-12
  items-center
  justify-between
  gap-1
  px-1
  pb-1
  sm:h-14
  sm:gap-4
  sm:px-2
  sm:pb-2
`

const Controls = tiwi.div`
  flex
  items-center
  sm:gap-1
`

const Lights = tiwi.span`
  cosmos-lights
  me-2
  hidden
  min-[480px]:block
  sm:me-6
`

const Tool = tiwi(Button)`
  grid
  h-8
  w-8
  shrink-0
  place-items-center
  rounded-lg
  hover:bg-fill-2
  aria-pressed:bg-accent
  aria-pressed:text-on-accent
  sm:h-9
  sm:w-9
`

const SplitLabel = tiwi.span`
  hidden
  text-xs
  font-medium
  sm:block
`

const Split = tiwi(Tool)`
  flex
  w-auto
  items-center
  gap-2
  px-2
  whitespace-nowrap
  sm:w-auto
  sm:px-3
`

const Workspace = tiwi.div`
  grid
  h-[clamp(365px,47vw,496px)]
  transition-[grid-template-columns]
  duration-(--motion-move)
  ease-morph
  ${{
    layout: {
      sidebar: `grid-cols-[54px_minmax(0,1fr)] sm:grid-cols-[200px_minmax(0,1fr)] lg:grid-cols-[228px_minmax(0,1fr)]`,
      top: `grid-cols-[0px_minmax(0,1fr)]`,
    },
  }}
`

const Rail = tiwi.div`
  overflow-hidden
  transition-opacity
  duration-(--motion-state)
  ${{
    hidden: `opacity-0`,
  }}
`

const RailContents = tiwi.div`
  flex
  w-[54px]
  flex-col
  gap-1
  pe-1.5
  sm:w-[200px]
  sm:gap-5
  sm:pe-3
  lg:w-[228px]
`

const SpaceList = tiwi.div`
  flex
  flex-col
  gap-1
  sm:flex-row
`

const SpaceButton = tiwi(Button)`
  flex
  min-h-10
  flex-1
  flex-col
  items-center
  justify-center
  gap-1.5
  rounded-lg
  text-[11px]
  font-medium
  hover:bg-fill-2
  aria-pressed:bg-[light-dark(#fff,#414862)]
  aria-pressed:shadow-sm
  sm:h-16
`

const SpaceName = tiwi.span`
  hidden
  sm:block
`

const Tint = tiwi.span`
  ${{
    space: {
      work: `text-[light-dark(#2855e0,#79acff)]`,
      research: `text-[light-dark(#8734cc,#de9ffd)]`,
      personal: `text-[light-dark(#c04818,#ff955c)]`,
    },
  }}
`

const Group = tiwi(Collapsible.Root)`
  min-w-0
`

const GroupLabel = tiwi(Collapsible.Trigger)`
  flex
  h-8
  w-full
  items-center
  justify-center
  gap-1
  rounded-md
  text-xs
  font-semibold
  text-secondary
  hover:text-primary
  sm:justify-start
  sm:px-2
  [&[aria-expanded=false]_svg]:-rotate-90
`

const Panel = tiwi(Collapsible.Panel)`
  space-y-1
`

const Tab = tiwi(Button)`
  flex
  h-10
  min-w-0
  items-center
  justify-center
  gap-2.5
  rounded-lg
  px-1
  text-xs
  font-medium
  hover:bg-fill-2
  aria-pressed:bg-[light-dark(#fff,#414862)]
  aria-pressed:shadow-sm
  sm:justify-start
  sm:px-3
  sm:text-sm
  ${{
    vertical: `w-full`,
    horizontal: `flex-1 rounded-b-none`,
  }}
`

const TabName = tiwi.span`
  hidden
  truncate
  sm:block
`

const View = tiwi.div`
  grid
  min-h-0
  transition-[grid-template-rows]
  duration-(--motion-move)
  ease-morph
  ${{
    layout: {
      sidebar: `grid-rows-[0px_minmax(0,1fr)]`,
      top: `grid-rows-[40px_minmax(0,1fr)]`,
    },
  }}
`

const Strip = tiwi.div`
  flex
  items-end
  gap-1
  overflow-hidden
  px-1
`

const SwitchSpace = tiwi.select`
  mb-1
  h-8
  w-23
  rounded-md
  bg-fill-2
  px-1
  text-xs
  font-medium
  sm:w-28
`

const Pages = tiwi.div`
  grid
  min-h-0
  grid-rows-[100%]
  overflow-hidden
  rounded-xl
  shadow-sm
  transition-[grid-template-columns,gap]
  duration-(--motion-resize)
  ease-morph
  grid-cols-[1fr_0fr]
  ${{
    split: `
      gap-1.5
      grid-cols-[1fr_1fr]
      max-sm:grid-cols-1
      max-sm:grid-rows-2
    `,
  }}
`

const Pane = tiwi.div`
  min-h-0
  min-w-0
  overflow-hidden
  rounded-lg
`

const Caption = tiwi.figcaption`
  mt-7
  px-4
  text-center
  text-sm
  font-medium
  text-white/90
`

//
// Component.
//

export const BrowserPreview: FC = () => {
  const t = useTranslations()
  const [layout, setLayout] = useState<'sidebar' | 'top'>('sidebar')
  const [space, setSpace] = useState<Space>('work')
  const [selected, setSelected] = useState<Record<Space, PageId>>({
    work: 'mountain', research: 'code', personal: 'prism',
  })
  const [isSplit, setIsSplit] = useState(false)
  const isVertical = layout === 'sidebar'
  const pages = PAGES[space]
  const page = selected[space]
  const adjacent = (step: number) => pages[(pages.indexOf(page) + step + pages.length) % pages.length]
  const select = (id: PageId) => setSelected(current => Object.assign({}, current, { [space]: id }))

  const tabs = pages.map(id => (
    <Tab
      key={id}
      aria-label={t(`cosmos.${id}`)}
      title={t(`cosmos.${id}`)}
      aria-pressed={page === id}
      $vertical={isVertical}
      $horizontal={!isVertical}
      onClick={() => select(id)}
    >
      <TabIcon page={id} />
      <TabName>{t(`cosmos.${id}`)}</TabName>
    </Tab>
  ))

  return (
    <Demo aria-label={t('cosmos.demo', { product: BRAND.cosmos })}>
      <Modes
        aria-label={t('cosmos.layout')}
        value={[layout]}
        onValueChange={values => {
          if (values[0] === 'top' || values[0] === 'sidebar') {
            setLayout(values[0])
          }
        }}
      >
        {(['sidebar', 'top'] as const).map(mode => (
          <Mode key={mode} value={mode}>
            <ProductGlyph name={mode} />
            {t(`cosmos.${mode}`)}
          </Mode>
        ))}
      </Modes>
      <Window
        onKeyDown={event => {
          if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'l') {
            event.preventDefault()
            event.currentTarget.querySelector('input')?.focus()
          }
        }}
      >
        <Tools>
          <Controls>
            <Lights aria-hidden="true" />
            <Tool aria-label={t('cosmos.back')} title={t('cosmos.back')} onClick={() => select(adjacent(-1))}>
              <ProductGlyph name="back" size={16} />
            </Tool>
            <Tool aria-label={t('cosmos.next')} title={t('cosmos.next')} onClick={() => select(adjacent(1))}>
              <ProductGlyph name="next" size={16} />
            </Tool>
          </Controls>
          <PreviewAddress pages={pages} page={page} onSelect={select} />
          <Split aria-label={t('cosmos.split')} title={t('cosmos.split')} aria-pressed={isSplit} onClick={() => setIsSplit(!isSplit)}>
            <ProductGlyph name="split" />
            <SplitLabel>{t('cosmos.split')}</SplitLabel>
          </Split>
        </Tools>
        <Workspace $layout={layout}>
          <Rail inert={!isVertical} $hidden={!isVertical}>
            <RailContents>
              <SpaceList role="group" aria-label={t('cosmos.spaces')}>
                {SPACES.map(id => (
                  <SpaceButton
                    key={id}
                    aria-label={t(`cosmos.${id}`)}
                    title={t(`cosmos.${id}`)}
                    aria-pressed={space === id}
                    onClick={() => setSpace(id)}
                  >
                    <Tint $space={id}><ProductGlyph name={id} /></Tint>
                    <SpaceName>{t(`cosmos.${id}`)}</SpaceName>
                  </SpaceButton>
                ))}
              </SpaceList>
              {(['pinned', 'tabs'] as const).map((group, index) => (
                <Group key={group} defaultOpen>
                  <GroupLabel aria-label={t(`cosmos.${group}`)} title={t(`cosmos.${group}`)}>
                    <ProductGlyph name="down" size={14} />
                    <SpaceName>{t(`cosmos.${group}`)}</SpaceName>
                  </GroupLabel>
                  <Panel>{isVertical && (index === 0 ? tabs.slice(0, 2) : tabs.slice(2))}</Panel>
                </Group>
              ))}
            </RailContents>
          </Rail>
          <View $layout={layout}>
            <Strip inert={isVertical}>
              <SwitchSpace
                aria-label={t('cosmos.spaces')}
                value={space}
                onChange={event => setSpace(event.target.value as Space)}
              >
                {SPACES.map(id => <option key={id} value={id}>{t(`cosmos.${id}`)}</option>)}
              </SwitchSpace>
              {!isVertical && tabs}
            </Strip>
            <Pages $split={isSplit} aria-live="polite">
              <Pane><PreviewPage page={page} /></Pane>
              <Pane>{isSplit && <PreviewPage page={adjacent(1)} />}</Pane>
            </Pages>
          </View>
        </Workspace>
      </Window>
      <Caption>{t('cosmos.preview')}</Caption>
    </Demo>
  )
}
