import { BRAND } from '../brand'
import {
  RFD_BRAND_NAME_PLACEHOLDER,
  RFD_CATEGORIES,
  RFD_COUNTS,
  RFD_INDEX as RAW_RFD_INDEX,
  RFD_RAW_TOTAL,
  RFD_REPO_URL_PLACEHOLDER,
} from '../generated/rfdIndex'
import type { RfdMeta, RfdStatus, RfdStatusCounts, RfdVisibility } from '../generated/rfdIndex'

export type { RfdMeta, RfdStatus, RfdStatusCounts, RfdVisibility }
export { RFD_CATEGORIES, RFD_COUNTS, RFD_RAW_TOTAL }

export type RfdStatusFilterValue = 'all' | RfdStatus

export interface RfdFilterCriteria {
  readonly isCore: boolean
  readonly query: string
  readonly status: RfdStatusFilterValue
  readonly category: string
}

export interface RfdAdjacent {
  readonly previous: RfdMeta | undefined
  readonly next: RfdMeta | undefined
}

export interface RfdHeading {
  readonly slug: string
  readonly title: string
  readonly level: number
}

interface RfdBody {
  readonly html: string
  readonly headings: readonly RfdHeading[]
}

function resolveBrandText(text: string): string {
  return text.replaceAll(RFD_BRAND_NAME_PLACEHOLDER, BRAND.name)
}

function resolveRepoText(text: string): string {
  return text.replaceAll(RFD_REPO_URL_PLACEHOLDER, BRAND.repoUrl)
}

export const RFD_INDEX: readonly RfdMeta[] = RAW_RFD_INDEX.map(rfd => ({
  ...rfd,
  title: resolveBrandText(rfd.title),
  tldr: resolveBrandText(rfd.tldr),
  whyItMatters: resolveBrandText(rfd.whyItMatters),
  keyTradeoff: resolveBrandText(rfd.keyTradeoff),
  summary: resolveBrandText(rfd.summary),
  rawSourceUrl: resolveRepoText(rfd.rawSourceUrl),
}))

const RFD_BY_ID = new Map<string, RfdMeta>(RFD_INDEX.map(rfd => [rfd.id, rfd]))
const RFD_INDEX_BY_ID = new Map<string, number>(RFD_INDEX.map((rfd, index) => [rfd.id, index]))

const rfdBodyModules = import.meta.glob<RfdBody>('../generated/rfds/*.ts')

export function formatRfdId(id: string): string {
  return `D${id.slice(1).padStart(3, '0')}`
}

// Keep the full source category in URLs and searches, even where the column is narrow.
const SHORT_AREAS: Readonly<Record<string, string>> = {
  'Base and build': 'Base',
  'Users, files and state': 'User files',
  'Agents and safety': 'Agents',
  'Hardware and power': 'Hardware',
  'Project and process': 'Project',
  'App state and integrations': 'App state',
}

export function formatRfdArea(category: string): string {
  return SHORT_AREAS[category] ?? category
}

export function getRelatedRfds(rfd: RfdMeta): readonly RfdMeta[] {
  const linked = [rfd.citations, rfd.supersedes, rfd.supersededBy, rfd.refines, rfd.refinedBy].flat()
  return RFD_INDEX.filter(other =>
    other.id !== rfd.id && (linked.includes(other.id) || other.citations.includes(rfd.id)),
  )
}

export function normalizeRfdId(raw: string): string | undefined {
  const trimmed = raw.trim()
  const match = trimmed.match(/^[dD]?0*(\d+)$/)
  if (!match) {
    return undefined
  }
  const num = Number.parseInt(match[1], 10)
  if (!Number.isFinite(num) || num <= 0) {
    return undefined
  }
  return `D${num}`
}

export function findRfdByParam(param: string): RfdMeta | undefined {
  const normalized = normalizeRfdId(param)
  if (normalized === undefined) {
    return undefined
  }
  return RFD_BY_ID.get(normalized)
}

export function getAdjacentRfds(id: string): RfdAdjacent {
  const index = RFD_INDEX_BY_ID.get(id)
  if (index === undefined) {
    return { previous: undefined, next: undefined }
  }
  return {
    previous: index > 0 ? RFD_INDEX[index - 1] : undefined,
    next: index + 1 < RFD_INDEX.length ? RFD_INDEX[index + 1] : undefined,
  }
}

export function filterRfds(
  records: readonly RfdMeta[],
  criteria: RfdFilterCriteria,
): readonly RfdMeta[] {
  const { isCore, query, status, category } = criteria
  const trimmedQuery = query.trim().toLowerCase()
  const normalizedQueryId = trimmedQuery.length > 0 ? normalizeRfdId(trimmedQuery) : undefined

  return records.filter(rfd => {
    if (isCore && !rfd.isFeatured) {
      return false
    }
    if (status !== 'all' && rfd.status !== status) {
      return false
    }
    if (category.length > 0 && rfd.category !== category) {
      return false
    }
    if (trimmedQuery.length === 0) {
      return true
    }
    if (normalizedQueryId !== undefined) {
      return rfd.id === normalizedQueryId
    }
    const searchable = [
      rfd.id,
      rfd.slug,
      rfd.title,
      rfd.summary,
      rfd.tldr,
      rfd.whyItMatters,
      rfd.keyTradeoff,
      rfd.category,
      formatRfdArea(rfd.category),
      ...rfd.specs,
    ]
      .join(' ')
      .toLowerCase()
    return searchable.includes(trimmedQuery)
  })
}

export async function loadRfdBody(id: string): Promise<RfdBody | undefined> {
  const loader = rfdBodyModules[`../generated/rfds/${id}.ts`]
  if (loader === undefined) {
    return undefined
  }
  const mod = await loader()
  return {
    html: resolveBrandText(resolveRepoText(mod.html)),
    headings: mod.headings.map(({ slug, title, level }) => ({
      slug, title: resolveBrandText(title), level,
    })),
  }
}

export function getRepoFileUrl(repoRelativePath: string): string {
  const clean = repoRelativePath.replace(/^\/+/, '')
  const mode = clean.endsWith('/') ? 'tree' : 'blob'
  return `${BRAND.repoUrl}/${mode}/main/${clean}`
}
