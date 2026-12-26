import type { FC } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { getGuideChapterPath, interpolateBrand } from '../content/guide'
import type { GuideChapter, GuideDiagramKind } from '../content/guide'
import { useLocale } from '../i18n'
import { GuideRfdLinks } from './guideRfdLinks'

//
// Props.
//

interface GuideDiagramProps {
  readonly kind: GuideDiagramKind
  readonly chapters: readonly GuideChapter[]
}

//
// Style.
//

const Frame = tiwi.figure`
  my-6
  overflow-hidden
  rounded-2xl
  border
  border-line-0
  bg-surface-2
`

const FrameHeader = tiwi.figcaption`
  flex
  flex-wrap
  items-center
  justify-between
  gap-2
  border-b
  border-line-0
  bg-surface-3
  px-4
  py-2.5
  text-xs
  font-medium
  text-secondary
`

const FrameBody = tiwi.div`
  p-4
  sm:p-5
`

const FrameFooter = tiwi.div`
  border-t
  border-line-0
  bg-surface-3
  px-4
  py-2.5
  text-xs
  text-secondary
`

const GuaranteesGrid = tiwi.div`
  my-6
  grid
  grid-cols-1
  gap-3
  sm:grid-cols-2
`

const GuaranteeCard = tiwi.div`
  flex
  flex-col
  justify-between
  gap-3
  rounded-2xl
  border
  border-line-0
  bg-surface-2
  p-4

  ${{
    wide: `
      sm:col-span-2
    `,
  }}
`

const GuaranteeTop = tiwi.div`
  space-y-1.5
`

const GuaranteeIndex = tiwi.span`
  inline-block
  font-mono
  text-code-xs
  tabular-nums
  text-secondary-solid
`

const CardTitle = tiwi.h3`
  text-sm
  font-semibold
  text-primary
`

const CardBody = tiwi.p`
  text-xs
  leading-relaxed
  text-secondary
`

const ChapterMapGrid = tiwi.div`
  my-6
  grid
  grid-cols-1
  gap-3
  sm:grid-cols-2
`

const ChapterMapLink = tiwi(Link)`
  flex
  min-w-0
  flex-col
  gap-1.5
  rounded-2xl
  border
  border-line-0
  bg-surface-2
  p-4
  transition-colors
  hover:border-line-1
  hover:bg-fill-1

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const ChapterMapMeta = tiwi.span`
  font-mono
  text-code-xs
  tabular-nums
  text-secondary-solid
`

const ChapterMapTitle = tiwi.span`
  text-sm
  font-semibold
  text-primary
`

const ChapterMapSummary = tiwi.span`
  text-xs
  leading-relaxed
  text-secondary
`

const TreeRootRow = tiwi.div`
  flex
  flex-wrap
  items-center
  justify-between
  gap-2
  rounded-xl
  border
  border-line-0
  bg-surface-1
  px-3.5
  py-2.5
`

const TreeRootName = tiwi.span`
  font-mono
  text-code-sm
  font-medium
  text-primary
`

const TreeBranchList = tiwi.div`
  mt-3
  space-y-2.5
  border-s
  border-line-1
  ms-3
  ps-3.5
`

const TreeNode = tiwi.div`
  flex
  flex-col
  gap-1.5
  rounded-xl
  border
  border-line-0
  bg-surface-1
  p-3

  ${{
    separated: `
      border-dashed
      border-line-1
    `,
  }}
`

const TreeNodeTop = tiwi.div`
  flex
  flex-wrap
  items-center
  justify-between
  gap-2
`

const MonoFolder = tiwi.code`
  font-mono
  text-code-sm
  font-medium
  text-primary
`

const Badge = tiwi.span`
  inline-flex
  shrink-0
  items-center
  rounded-md
  px-2
  py-0.5
  font-mono
  text-code-xs
  font-medium

  ${{
    $defaultVariants: {
      tone: 'neutral',
    },
    tone: {
      neutral: `
        bg-fill-2
        text-secondary
      `,
      accent: `
        bg-accent-tint
        text-primary
      `,
      positive: `
        bg-fill-1
        border
        border-line-1
        text-positive
      `,
      caution: `
        bg-notice-fill
        border
        border-notice-line
        text-notice-text
      `,
    },
  }}
`

const TwoColGrid = tiwi.div`
  grid
  grid-cols-1
  gap-3
  sm:grid-cols-2
`

const ThreeColGrid = tiwi.div`
  grid
  grid-cols-1
  gap-3
  sm:grid-cols-3
`

const SubCard = tiwi.div`
  space-y-1.5
  rounded-xl
  border
  border-line-0
  bg-surface-1
  p-3.5
`

const SubCardWide = tiwi.div`
  mt-3
  space-y-1.5
  rounded-xl
  border
  border-line-0
  bg-surface-1
  p-3.5
`

const UnlockBar = tiwi.div`
  mt-3
  flex
  flex-col
  gap-1
  rounded-xl
  border
  border-line-0
  bg-surface-3
  px-3.5
  py-2.5
  sm:flex-row
  sm:items-center
  sm:justify-between
`

const UnlockLabel = tiwi.span`
  font-mono
  text-code-xs
  font-medium
  text-secondary-solid
`

const UnlockValue = tiwi.span`
  font-mono
  text-code-xs
  text-primary
`

const DialogHeader = tiwi.div`
  flex
  flex-wrap
  items-start
  justify-between
  gap-3
  border-b
  border-line-0
  pb-3.5
`

const DialogAppMeta = tiwi.div`
  space-y-0.5
`

const DialogRows = tiwi.div`
  divide-y
  divide-line-0
`

const DialogRow = tiwi.div`
  flex
  items-start
  justify-between
  gap-3
  py-3
`

const DialogRowText = tiwi.div`
  min-w-0
  space-y-0.5
`

const DialogRowTitle = tiwi.p`
  text-xs
  font-medium
  text-primary
`

const DialogRowReason = tiwi.p`
  text-xs
  leading-relaxed
  text-secondary
`

const BarGroup = tiwi.div`
  space-y-3
`

const BarRow = tiwi.div`
  space-y-1.5
`

const BarLabelRow = tiwi.div`
  flex
  flex-wrap
  items-center
  justify-between
  gap-2
  text-xs
`

const BarLabel = tiwi.span`
  text-secondary
`

const BarMetric = tiwi.span`
  font-mono
  text-code-xs
  font-medium
  tabular-nums
  text-primary
`

const BarTrack = tiwi.div`
  h-2.5
  w-full
  overflow-hidden
  rounded-full
  bg-fill-2
`

const BarFill = tiwi.div`
  h-full
  rounded-full

  ${{
    size: {
      full: `
        w-full
        bg-fill-5
      `,
      delta: `
        w-3
        bg-accent
      `,
    },
  }}
`

const SlotGrid = tiwi.div`
  mt-4
  grid
  grid-cols-1
  gap-3
  border-t
  border-line-0
  pt-4
  sm:grid-cols-2
`

const TierList = tiwi.dl`
  mt-3
  space-y-2
`

const TierRow = tiwi.div`
  flex
  items-baseline
  justify-between
  gap-3
  border-t
  border-line-0
  pt-2
`

const TierKey = tiwi.dt`
  font-mono
  text-code-xs
  font-medium
  text-primary
`

const TierVal = tiwi.dd`
  text-xs
  text-secondary
`

const ScaleCode = tiwi.code`
  inline-block
  rounded-md
  border
  border-line-1
  bg-surface-2
  px-2
  py-0.5
  font-mono
  text-code-xs
  font-medium
  text-primary
`

//
// Component.
//

export const GuideDiagram: FC<GuideDiagramProps> = props => {
  const { kind, chapters } = props
  const { t, localize } = useLocale()

  if (kind === 'guarantees-grid') {
    const items = [
      {
        num: '01',
        title: t('guide.diagram.guarantees.g1.title'),
        body: t('guide.diagram.guarantees.g1.body'),
        rfds: ['D84'],
      },
      {
        num: '02',
        title: t('guide.diagram.guarantees.g2.title'),
        body: t('guide.diagram.guarantees.g2.body'),
        rfds: ['D85'],
      },
      {
        num: '03',
        title: t('guide.diagram.guarantees.g3.title'),
        body: t('guide.diagram.guarantees.g3.body'),
        rfds: ['D86'],
      },
      {
        num: '04',
        title: t('guide.diagram.guarantees.g4.title'),
        body: t('guide.diagram.guarantees.g4.body'),
        rfds: ['D87'],
      },
      {
        num: '05',
        title: t('guide.diagram.guarantees.g5.title'),
        body: t('guide.diagram.guarantees.g5.body'),
        rfds: ['D88'],
        isWide: true,
      },
    ]

    return (
      <GuaranteesGrid aria-label={t('guide.diagram.guarantees.label')}>
        {items.map(item => (
          <GuaranteeCard key={item.num} $wide={item.isWide}>
            <GuaranteeTop>
              <GuaranteeIndex>{item.num}</GuaranteeIndex>
              <CardTitle>{item.title}</CardTitle>
              <CardBody>{item.body}</CardBody>
            </GuaranteeTop>
            <GuideRfdLinks ids={item.rfds} isCompact />
          </GuaranteeCard>
        ))}
      </GuaranteesGrid>
    )
  }

  if (kind === 'chapter-map') {
    const rest = chapters.slice(1)
    return (
      <ChapterMapGrid aria-label={t('guide.diagram.chapterMap.label')}>
        {rest.map(chapter => (
          <ChapterMapLink
            key={chapter.slug}
            to={localize(getGuideChapterPath(chapter.slug))}
          >
            <ChapterMapMeta>
              {t('guide.diagram.chapterMap.chapterPrefix', { number: chapter.number })}
            </ChapterMapMeta>
            <ChapterMapTitle>{chapter.title}</ChapterMapTitle>
            <ChapterMapSummary>{interpolateBrand(chapter.summary)}</ChapterMapSummary>
          </ChapterMapLink>
        ))}
      </ChapterMapGrid>
    )
  }

  if (kind === 'folder-tree') {
    return (
      <Frame>
        <FrameHeader>
          <span>{t('guide.diagram.folderTree.caption')}</span>
        </FrameHeader>
        <FrameBody>
          <TreeRootRow>
            <TreeRootName>{t('guide.diagram.folderTree.homeRoot')}</TreeRootName>
            <Badge $tone="neutral">{t('guide.diagram.folderTree.homeBadge')}</Badge>
          </TreeRootRow>

          <TreeBranchList>
            <TreeNode>
              <TreeNodeTop>
                <MonoFolder>user/</MonoFolder>
                <Badge $tone="accent">{t('guide.diagram.folderTree.userBadge')}</Badge>
              </TreeNodeTop>
              <CardBody>{t('guide.diagram.folderTree.userDesc')}</CardBody>
            </TreeNode>

            <TreeNode>
              <TreeNodeTop>
                <MonoFolder>apps/&lt;app&gt;/data/</MonoFolder>
                <Badge $tone="neutral">{t('guide.diagram.folderTree.appsBadge')}</Badge>
              </TreeNodeTop>
              <CardBody>{t('guide.diagram.folderTree.appsDesc')}</CardBody>
            </TreeNode>

            <TreeNode>
              <TreeNodeTop>
                <MonoFolder>config/</MonoFolder>
                <Badge $tone="neutral">{t('guide.diagram.folderTree.configBadge')}</Badge>
              </TreeNodeTop>
              <CardBody>{t('guide.diagram.folderTree.configDesc')}</CardBody>
            </TreeNode>

            <TreeNode $separated>
              <TreeNodeTop>
                <MonoFolder>trash/ (sibling on volume)</MonoFolder>
                <Badge $tone="positive">{t('guide.diagram.folderTree.trashBadge')}</Badge>
              </TreeNodeTop>
              <CardBody>{t('guide.diagram.folderTree.trashDesc')}</CardBody>
            </TreeNode>
          </TreeBranchList>
        </FrameBody>
      </Frame>
    )
  }

  if (kind === 'account-vaults') {
    return (
      <Frame>
        <FrameHeader>
          <span>{t('guide.diagram.accounts.caption')}</span>
        </FrameHeader>
        <FrameBody>
          <TwoColGrid>
            <SubCard>
              <CardTitle>{t('guide.diagram.accounts.userA.title')}</CardTitle>
              <CardBody>{t('guide.diagram.accounts.userA.body')}</CardBody>
            </SubCard>
            <SubCard>
              <CardTitle>{t('guide.diagram.accounts.userB.title')}</CardTitle>
              <CardBody>{t('guide.diagram.accounts.userB.body')}</CardBody>
            </SubCard>
          </TwoColGrid>

          <SubCardWide>
            <CardTitle>{t('guide.diagram.accounts.shared.title')}</CardTitle>
            <CardBody>{t('guide.diagram.accounts.shared.body')}</CardBody>
          </SubCardWide>

          <UnlockBar>
            <UnlockLabel>{t('guide.diagram.accounts.unlockLabel')}</UnlockLabel>
            <UnlockValue>{t('guide.diagram.accounts.unlockValue')}</UnlockValue>
          </UnlockBar>
        </FrameBody>
      </Frame>
    )
  }

  if (kind === 'permission-dialog') {
    const permissions = [
      {
        name: t('guide.diagram.permissions.p1.name'),
        reason: t('guide.diagram.permissions.p1.reason'),
        state: t('guide.diagram.permissions.p1.state'),
        isAllowed: true,
      },
      {
        name: t('guide.diagram.permissions.p2.name'),
        reason: t('guide.diagram.permissions.p2.reason'),
        state: t('guide.diagram.permissions.p2.state'),
        isAllowed: true,
      },
      {
        name: t('guide.diagram.permissions.p3.name'),
        reason: t('guide.diagram.permissions.p3.reason'),
        state: t('guide.diagram.permissions.p3.state'),
        isAllowed: false,
      },
      {
        name: t('guide.diagram.permissions.p4.name'),
        reason: t('guide.diagram.permissions.p4.reason'),
        state: t('guide.diagram.permissions.p4.state'),
        isAllowed: true,
      },
    ]

    return (
      <Frame>
        <FrameHeader>
          <span>{t('guide.diagram.permissions.caption')}</span>
        </FrameHeader>
        <FrameBody>
          <SubCard>
            <DialogHeader>
              <DialogAppMeta>
                <CardTitle>{t('guide.diagram.permissions.appTitle')}</CardTitle>
                <CardBody>{t('guide.diagram.permissions.source')}</CardBody>
              </DialogAppMeta>
              <Badge $tone="accent">{t('guide.diagram.permissions.badge')}</Badge>
            </DialogHeader>

            <DialogRows>
              {permissions.map(item => (
                <DialogRow key={item.name}>
                  <DialogRowText>
                    <DialogRowTitle>{item.name}</DialogRowTitle>
                    <DialogRowReason>{item.reason}</DialogRowReason>
                  </DialogRowText>
                  <Badge $tone={item.isAllowed ? 'positive' : 'caution'}>{item.state}</Badge>
                </DialogRow>
              ))}
            </DialogRows>
          </SubCard>
        </FrameBody>
        <FrameFooter>{t('guide.diagram.permissions.footer')}</FrameFooter>
      </Frame>
    )
  }

  if (kind === 'update-layers') {
    return (
      <Frame>
        <FrameHeader>
          <span>{t('guide.diagram.updates.caption')}</span>
        </FrameHeader>
        <FrameBody>
          <BarGroup>
            <BarRow>
              <BarLabelRow>
                <BarLabel>{t('guide.diagram.updates.beforeLabel')}</BarLabel>
                <BarMetric>{t('guide.diagram.updates.beforeSize')}</BarMetric>
              </BarLabelRow>
              <BarTrack>
                <BarFill $size="full" />
              </BarTrack>
            </BarRow>

            <BarRow>
              <BarLabelRow>
                <BarLabel>{t('guide.diagram.updates.afterLabel')}</BarLabel>
                <BarMetric>{t('guide.diagram.updates.afterSize')}</BarMetric>
              </BarLabelRow>
              <BarTrack>
                <BarFill $size="delta" />
              </BarTrack>
            </BarRow>
          </BarGroup>

          <SlotGrid>
            <SubCard>
              <Badge $tone="positive">{t('guide.diagram.updates.slotALabel')}</Badge>
              <CardTitle>{t('guide.diagram.updates.slotATitle')}</CardTitle>
              <CardBody>{t('guide.diagram.updates.slotABody')}</CardBody>
            </SubCard>

            <SubCard>
              <Badge $tone="neutral">{t('guide.diagram.updates.slotBLabel')}</Badge>
              <CardTitle>{t('guide.diagram.updates.slotBTitle')}</CardTitle>
              <CardBody>{t('guide.diagram.updates.slotBBody')}</CardBody>
            </SubCard>
          </SlotGrid>
        </FrameBody>
      </Frame>
    )
  }

  if (kind === 'retention-timeline') {
    return (
      <Frame>
        <FrameHeader>
          <span>{t('guide.diagram.backup.caption')}</span>
        </FrameHeader>
        <FrameBody>
          <TwoColGrid>
            <SubCard>
              <TreeNodeTop>
                <CardTitle>{t('guide.diagram.backup.localTitle')}</CardTitle>
                <Badge $tone="accent">{t('guide.diagram.backup.localBadge')}</Badge>
              </TreeNodeTop>
              <TierList>
                <TierRow>
                  <TierKey>{t('guide.diagram.backup.localTier1')}</TierKey>
                  <TierVal>{t('guide.diagram.backup.localTier1Window')}</TierVal>
                </TierRow>
                <TierRow>
                  <TierKey>{t('guide.diagram.backup.localTier2')}</TierKey>
                  <TierVal>{t('guide.diagram.backup.localTier2Window')}</TierVal>
                </TierRow>
                <TierRow>
                  <TierKey>{t('guide.diagram.backup.localTier3')}</TierKey>
                  <TierVal>{t('guide.diagram.backup.localTier3Window')}</TierVal>
                </TierRow>
              </TierList>
            </SubCard>

            <SubCard>
              <TreeNodeTop>
                <CardTitle>{t('guide.diagram.backup.remoteTitle')}</CardTitle>
                <Badge $tone="positive">{t('guide.diagram.backup.remoteBadge')}</Badge>
              </TreeNodeTop>
              <TierList>
                <TierRow>
                  <TierKey>{t('guide.diagram.backup.remoteTier1')}</TierKey>
                  <TierVal>{t('guide.diagram.backup.remoteTier1Window')}</TierVal>
                </TierRow>
                <TierRow>
                  <TierKey>{t('guide.diagram.backup.remoteTier2')}</TierKey>
                  <TierVal>{t('guide.diagram.backup.remoteTier2Window')}</TierVal>
                </TierRow>
                <TierRow>
                  <TierKey>{t('guide.diagram.backup.remoteTier3')}</TierKey>
                  <TierVal>{t('guide.diagram.backup.remoteTier3Window')}</TierVal>
                </TierRow>
              </TierList>
            </SubCard>
          </TwoColGrid>
        </FrameBody>
        <FrameFooter>{t('guide.diagram.backup.unified')}</FrameFooter>
      </Frame>
    )
  }

  if (kind === 'container-bridge') {
    return (
      <Frame>
        <FrameHeader>
          <span>{t('guide.diagram.containers.caption')}</span>
        </FrameHeader>
        <FrameBody>
          <ThreeColGrid>
            <SubCard>
              <CardTitle>{t('guide.diagram.containers.hostTitle')}</CardTitle>
              <CardBody>{t('guide.diagram.containers.hostBody')}</CardBody>
            </SubCard>
            <SubCard>
              <CardTitle>{t('guide.diagram.containers.editorTitle')}</CardTitle>
              <CardBody>{t('guide.diagram.containers.editorBody')}</CardBody>
            </SubCard>
            <SubCard>
              <CardTitle>{t('guide.diagram.containers.envTitle')}</CardTitle>
              <CardBody>{t('guide.diagram.containers.envBody')}</CardBody>
            </SubCard>
          </ThreeColGrid>
        </FrameBody>
        <FrameFooter>{t('guide.diagram.containers.bridgeNote')}</FrameFooter>
      </Frame>
    )
  }

  return (
    <Frame>
      <FrameHeader>
        <span>{t('guide.diagram.agents.caption')}</span>
      </FrameHeader>
      <FrameBody>
        <ThreeColGrid>
          <SubCard>
            <ScaleCode>{t('guide.diagram.agents.s1.code')}</ScaleCode>
            <CardTitle>{t('guide.diagram.agents.s1.title')}</CardTitle>
            <CardBody>{t('guide.diagram.agents.s1.body')}</CardBody>
          </SubCard>
          <SubCard>
            <ScaleCode>{t('guide.diagram.agents.s2.code')}</ScaleCode>
            <CardTitle>{t('guide.diagram.agents.s2.title')}</CardTitle>
            <CardBody>{t('guide.diagram.agents.s2.body')}</CardBody>
          </SubCard>
          <SubCard>
            <ScaleCode>{t('guide.diagram.agents.s3.code')}</ScaleCode>
            <CardTitle>{t('guide.diagram.agents.s3.title')}</CardTitle>
            <CardBody>{t('guide.diagram.agents.s3.body')}</CardBody>
          </SubCard>
        </ThreeColGrid>
      </FrameBody>
      <FrameFooter>{t('guide.diagram.agents.footer')}</FrameFooter>
    </Frame>
  )
}
