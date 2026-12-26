export type GuideChapterStatus = 'active' | 'in-development' | 'planned' | 'proposal'

export type GuideCalloutTone = 'info' | 'status' | 'caution'

export type GuideDiagramKind =
  | 'guarantees-grid'
  | 'chapter-map'
  | 'folder-tree'
  | 'account-vaults'
  | 'permission-dialog'
  | 'update-layers'
  | 'retention-timeline'
  | 'container-bridge'
  | 'agent-safety'

export interface GuideKeyPoint {
  readonly title: string
  readonly body: string
}

export interface GuideCallout {
  readonly tone: GuideCalloutTone
  readonly title: string
  readonly body: string
}

export interface GuideSectionData {
  readonly id: string
  readonly title: string
  readonly paragraphs: readonly string[]
  readonly keyPoints?: readonly GuideKeyPoint[]
  readonly diagram?: GuideDiagramKind
  readonly callout?: GuideCallout
  readonly rfds?: readonly string[]
}

export interface GuideChapter {
  readonly number: string
  readonly slug: string
  readonly shortTitle: string
  readonly title: string
  readonly summary: string
  readonly lead: string
  readonly status: GuideChapterStatus
  readonly statusNote: string
  readonly sections: readonly GuideSectionData[]
  readonly rfds: readonly string[]
}
