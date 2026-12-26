import type { FC } from 'react'
import { Tabs } from '@base-ui/react/tabs'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'

//
// Types.
//

type LayoutMode = 'sidebar' | 'top-tabs'

//
// Style.
//

const Root = tiwi(Tabs.Root)`
  space-y-5
`

const SwitcherBar = tiwi.div`
  flex
  flex-col
  gap-4
  sm:flex-row
  sm:items-center
  sm:justify-between
`

const TabTrack = tiwi(Tabs.List)`
  inline-flex
  w-full
  items-center
  gap-1
  rounded-xl
  border
  border-line-0
  bg-surface-2
  p-1
  sm:w-auto
`

const ModeTab = tiwi(Tabs.Tab)`
  inline-flex
  min-h-11
  flex-1
  cursor-pointer
  items-center
  justify-center
  rounded-lg
  px-3.5
  py-2
  text-xs
  font-medium
  text-secondary
  transition-colors
  motion-reduce:transition-none
  hover:text-primary
  sm:min-h-9
  sm:flex-initial
  sm:px-4

  data-[active]:bg-accent-tint
  data-[active]:text-accent-ink

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const Panel = tiwi(Tabs.Panel)`
  space-y-4
`

const Caption = tiwi.p`
  max-w-2xl
  text-sm
  leading-relaxed
  text-secondary
`

const BrowserWindow = tiwi.div`
  overflow-hidden
  rounded-window
  border
  border-line-1
  bg-chrome
  shadow-lg
`

const TopChrome = tiwi.div`
  flex
  items-center
  gap-3
  border-b
  border-line-0
  bg-surface-2
  px-3.5
  py-2.5
`

const TrafficDots = tiwi.div`
  flex
  shrink-0
  items-center
  gap-1.5
`

const TrafficDot = tiwi.span`
  h-2.5
  w-2.5
  rounded-full
  bg-fill-4
`

const TopTabStrip = tiwi.div`
  flex
  min-w-0
  flex-1
  items-center
  gap-1.5
  overflow-hidden
`

const TopTabItem = tiwi.div`
  min-w-0
  items-center
  gap-1.5
  truncate
  rounded-md
  px-2.5
  py-1
  text-xs
  font-medium
  text-secondary

  ${{
    $defaultVariants: {
      visibility: 'always',
    },
    visibility: {
      always: `
        flex
      `,
      desktop: `
        hidden
        sm:flex
      `,
    },
    active: `
      bg-surface-1
      text-primary
      shadow-xs
    `,
  }}
`

const TabDot = tiwi.span`
  h-1.5
  w-1.5
  shrink-0
  rounded-full
  bg-accent
`

const TopToolbar = tiwi.div`
  flex
  items-center
  gap-2
  border-b
  border-line-0
  bg-surface-1
  px-3.5
  py-2
`

const NavPill = tiwi.span`
  hidden
  h-6
  w-6
  items-center
  justify-center
  rounded-md
  bg-fill-1
  text-xs
  text-secondary
  sm:inline-flex
`

const AddressBar = tiwi.div`
  flex
  min-w-0
  flex-1
  items-center
  justify-between
  gap-2
  rounded-lg
  border
  border-line-0
  bg-surface-2
  px-3
  py-1.5
`

const AddressText = tiwi.span`
  truncate
  font-mono
  text-code-xs
  text-secondary
`

const ModeTag = tiwi.span`
  shrink-0
  rounded-full
  bg-accent-tint
  px-2
  py-0.5
  text-code-xs
  font-medium
  text-accent-ink
`

const SidebarBody = tiwi.div`
  grid
  grid-cols-1
  bg-surface-2
  sm:grid-cols-12
`

const SidebarRail = tiwi.div`
  flex
  flex-col
  gap-3.5
  border-b
  border-line-0
  bg-surface-2
  p-3.5
  sm:col-span-4
  sm:border-b-0
  sm:border-e
  lg:col-span-3
`

const SidebarHeader = tiwi.div`
  flex
  items-center
  justify-between
  gap-2
`

const SpaceChips = tiwi.div`
  flex
  items-center
  gap-1
`

const SpaceChip = tiwi.span`
  rounded-md
  px-2
  py-0.5
  text-code-xs
  font-medium
  text-secondary

  ${{
    active: `
      bg-accent-tint
      text-accent-ink
    `,
  }}
`

const SidebarAddress = tiwi.div`
  truncate
  rounded-lg
  border
  border-line-0
  bg-surface-1
  px-2.5
  py-1.5
  font-mono
  text-code-xs
  text-secondary
`

const SidebarSection = tiwi.div`
  space-y-1.5
`

const SidebarSectionLabel = tiwi.p`
  px-1
  text-code-xs
  font-medium
  text-secondary-solid
`

const PinnedGrid = tiwi.div`
  grid
  grid-cols-3
  gap-1.5
`

const PinnedTile = tiwi.div`
  flex
  h-8
  items-center
  justify-center
  rounded-lg
  border
  border-line-0
  bg-surface-1

  ${{
    active: `
      border-accent
      bg-accent-tint
    `,
  }}
`

const PinnedGlyph = tiwi.span`
  h-2.5
  w-2.5
  rounded-sm
  bg-fill-4

  ${{
    active: `
      bg-accent
    `,
  }}
`

const SidebarTabList = tiwi.div`
  space-y-1
`

const SidebarTabRow = tiwi.div`
  flex
  items-center
  gap-2
  rounded-lg
  px-2.5
  py-1.5
  text-xs
  text-secondary

  ${{
    active: `
      bg-surface-1
      font-medium
      text-primary
      shadow-xs
    `,
  }}
`

const ViewportShell = tiwi.div`
  min-w-0
  p-2.5
  sm:p-3

  ${{
    $defaultVariants: {
      layout: 'split',
    },
    layout: {
      split: `
        sm:col-span-8
        lg:col-span-9
      `,
      full: `
        bg-surface-2
      `,
    },
  }}
`

const PageCanvas = tiwi.div`
  flex
  min-h-60
  flex-col
  justify-between
  gap-5
  rounded-window-card
  border
  border-line-0
  bg-surface-1
  p-5
  sm:min-h-64
  sm:p-7
`

const PageCopy = tiwi.div`
  max-w-lg
  space-y-2.5
`

const PageEyebrow = tiwi.p`
  font-mono
  text-code-xs
  font-medium
  text-accent-ink
`

const PageHeading = tiwi.p`
  text-base
  leading-snug
  font-semibold
  text-primary
  sm:text-lg
`

const PageBody = tiwi.p`
  text-xs
  leading-relaxed
  text-secondary
  sm:text-sm
`

const PageSkeletonRow = tiwi.div`
  grid
  grid-cols-2
  gap-2.5
  sm:grid-cols-3
`

const PageSkeletonCard = tiwi.div`
  space-y-2
  rounded-xl
  border
  border-line-0
  bg-surface-2
  p-3
`

const SkeletonBar = tiwi.div`
  h-2
  rounded-full
  bg-fill-3

  ${{
    width: {
      short: `
        w-1/2
      `,
      medium: `
        w-3/4
      `,
      accent: `
        w-2/5
        bg-accent-tint
      `,
    },
  }}
`

//
// Component.
//

export const CosmosLayoutPreview: FC = () => {
  const t = useTranslations()
  const defaultMode: LayoutMode = 'sidebar'

  const renderPageCanvas = (modeBadge: string) => (
    <PageCanvas>
      <PageCopy>
        <PageEyebrow>{t('product.cosmos.preview.docEyebrow')}</PageEyebrow>
        <PageHeading>{t('product.cosmos.preview.docHeading')}</PageHeading>
        <PageBody>{t('product.cosmos.preview.docBody')}</PageBody>
      </PageCopy>

      <PageSkeletonRow aria-hidden="true">
        <PageSkeletonCard>
          <SkeletonBar $width="accent" />
          <SkeletonBar $width="medium" />
        </PageSkeletonCard>
        <PageSkeletonCard>
          <SkeletonBar $width="short" />
          <SkeletonBar $width="medium" />
        </PageSkeletonCard>
        <PageSkeletonCard>
          <ModeTag>{modeBadge}</ModeTag>
        </PageSkeletonCard>
      </PageSkeletonRow>
    </PageCanvas>
  )

  return (
    <Root defaultValue={defaultMode}>
      <SwitcherBar>
        <TabTrack aria-label={t('product.cosmos.layouts.tabsLabel')}>
          <ModeTab value="sidebar">{t('product.cosmos.layouts.sidebar.label')}</ModeTab>
          <ModeTab value="top-tabs">{t('product.cosmos.layouts.topTabs.label')}</ModeTab>
        </TabTrack>
      </SwitcherBar>

      <Panel value="sidebar">
        <Caption>{t('product.cosmos.layouts.sidebar.caption')}</Caption>

        <BrowserWindow aria-label={t('product.cosmos.layouts.sidebar.label')}>
          <SidebarBody>
            <SidebarRail>
              <SidebarHeader>
                <TrafficDots aria-hidden="true">
                  <TrafficDot />
                  <TrafficDot />
                  <TrafficDot />
                </TrafficDots>

                <SpaceChips>
                  <SpaceChip $active>{t('product.cosmos.preview.spaceWork')}</SpaceChip>
                  <SpaceChip>{t('product.cosmos.preview.spacePersonal')}</SpaceChip>
                </SpaceChips>
              </SidebarHeader>

              <SidebarAddress>{t('product.cosmos.preview.url')}</SidebarAddress>

              <SidebarSection>
                <SidebarSectionLabel>{t('product.cosmos.preview.pinnedLabel')}</SidebarSectionLabel>
                <PinnedGrid aria-hidden="true">
                  <PinnedTile $active>
                    <PinnedGlyph $active />
                  </PinnedTile>
                  <PinnedTile>
                    <PinnedGlyph />
                  </PinnedTile>
                  <PinnedTile>
                    <PinnedGlyph />
                  </PinnedTile>
                </PinnedGrid>
              </SidebarSection>

              <SidebarSection>
                <SidebarSectionLabel>{t('product.cosmos.preview.tabsLabel')}</SidebarSectionLabel>
                <SidebarTabList>
                  <SidebarTabRow $active>
                    <TabDot aria-hidden="true" />
                    <span>{t('product.cosmos.preview.tab1')}</span>
                  </SidebarTabRow>
                  <SidebarTabRow>
                    <span>{t('product.cosmos.preview.tab2')}</span>
                  </SidebarTabRow>
                  <SidebarTabRow>
                    <span>{t('product.cosmos.preview.tab3')}</span>
                  </SidebarTabRow>
                </SidebarTabList>
              </SidebarSection>
            </SidebarRail>

            <ViewportShell>
              {renderPageCanvas(t('product.cosmos.preview.modeBadgeSidebar'))}
            </ViewportShell>
          </SidebarBody>
        </BrowserWindow>
      </Panel>

      <Panel value="top-tabs">
        <Caption>{t('product.cosmos.layouts.topTabs.caption')}</Caption>

        <BrowserWindow aria-label={t('product.cosmos.layouts.topTabs.label')}>
          <TopChrome>
            <TrafficDots aria-hidden="true">
              <TrafficDot />
              <TrafficDot />
              <TrafficDot />
            </TrafficDots>

            <TopTabStrip>
              <TopTabItem $active>
                <TabDot aria-hidden="true" />
                <span>{t('product.cosmos.preview.tab1')}</span>
              </TopTabItem>
              <TopTabItem>
                <span>{t('product.cosmos.preview.tab2')}</span>
              </TopTabItem>
              <TopTabItem $visibility="desktop">
                <span>{t('product.cosmos.preview.tab3')}</span>
              </TopTabItem>
            </TopTabStrip>
          </TopChrome>

          <TopToolbar>
            <NavPill aria-hidden="true">&lsaquo;</NavPill>
            <NavPill aria-hidden="true">&rsaquo;</NavPill>
            <AddressBar>
              <AddressText>{t('product.cosmos.preview.url')}</AddressText>
              <ModeTag>{t('product.cosmos.preview.modeBadgeTop')}</ModeTag>
            </AddressBar>
          </TopToolbar>

          <ViewportShell $layout="full">
            {renderPageCanvas(t('product.cosmos.preview.modeBadgeTop'))}
          </ViewportShell>
        </BrowserWindow>
      </Panel>
    </Root>
  )
}
