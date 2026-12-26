import { BRAND } from '../brand'
import {
  RFD_BRAND_NAME_PLACEHOLDER,
  RFD_CATEGORIES,
  RFD_COUNTS,
  RFD_INDEX as RAW_RFD_INDEX,
  RFD_RAW_TOTAL,
  RFD_REPO_URL_PLACEHOLDER,
  RFD_UNPUBLISHED_FILES,
} from '../generated/rfdIndex'
import type { RfdMeta, RfdStatus, RfdStatusCounts, RfdVisibility } from '../generated/rfdIndex'

export type { RfdMeta, RfdStatus, RfdStatusCounts, RfdVisibility }
export { RFD_CATEGORIES, RFD_COUNTS, RFD_RAW_TOTAL }

export type RfdStatusFilterValue = 'all' | RfdStatus

export interface RfdFilterCriteria {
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

export const RFD_INDEX: readonly RfdMeta[] = RAW_RFD_INDEX.map(rfd => {
  const tldr = resolveBrandText(rfd.tldr)
  return {
    ...rfd,
    title: resolveBrandText(rfd.title),
    tldr,
    whyItMatters: resolveBrandText(rfd.whyItMatters),
    keyTradeoff: resolveBrandText(rfd.keyTradeoff),
    summary: tldr,
    rawSourceUrl: resolveRepoText(rfd.rawSourceUrl),
  }
})

// Lead with one piece each on the base, home directory and desktop.
const leadOrder = new Map([['D18', 0], ['D25', 1], ['D63', 2]])
export const RFD_FEATURED = RFD_INDEX.filter(rfd => rfd.isFeatured).sort(
  (a, b) => (leadOrder.get(a.id) ?? leadOrder.size) - (leadOrder.get(b.id) ?? leadOrder.size),
)

const RFD_BY_ID = new Map<string, RfdMeta>(RFD_INDEX.map(rfd => [rfd.id, rfd]))
const RFD_INDEX_BY_ID = new Map<string, number>(RFD_INDEX.map((rfd, index) => [rfd.id, index]))

const rfdBodyModules = import.meta.glob<RfdBody>('../generated/rfds/*.ts')

export function formatRfdId(id: string): string {
  return `D${id.slice(1).padStart(3, '0')}`
}

export function getRelatedRfds(rfd: RfdMeta): readonly RfdMeta[] {
  return RFD_INDEX.filter(other => other.id !== rfd.id &&
    (rfd.citations.includes(other.id) || other.citations.includes(rfd.id)))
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

export function findRfdById(id: string): RfdMeta | undefined {
  return RFD_BY_ID.get(id)
}

export function findRfdByParam(param: string): RfdMeta | undefined {
  const normalized = normalizeRfdId(param)
  if (normalized === undefined) {
    return undefined
  }
  return RFD_BY_ID.get(normalized)
}

export function getUnpublishedRfdSourceUrl(id: string): string | undefined {
  const fileName = RFD_UNPUBLISHED_FILES[id]
  if (fileName === undefined) {
    return undefined
  }
  return getRfdSourceUrl(fileName)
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

export function isValidRfdStatusFilter(value: string): value is RfdStatusFilterValue {
  return (
    value === 'all' ||
    value === 'decided' ||
    value === 'refined' ||
    value === 'superseded' ||
    value === 'reversed'
  )
}

export function filterRfds(
  records: readonly RfdMeta[],
  criteria: RfdFilterCriteria,
): readonly RfdMeta[] {
  const { query, status, category } = criteria
  const trimmedQuery = query.trim().toLowerCase()
  const normalizedQueryId = trimmedQuery.length > 0 ? normalizeRfdId(trimmedQuery) : undefined

  return records.filter(rfd => {
    if (status !== 'all' && rfd.status !== status) {
      return false
    }
    if (category.length > 0 && rfd.category !== category) {
      return false
    }
    if (trimmedQuery.length === 0) {
      return true
    }
    if (normalizedQueryId !== undefined && rfd.id === normalizedQueryId) {
      return true
    }
    const searchable = [
      rfd.id,
      rfd.slug,
      rfd.title,
      rfd.tldr,
      rfd.whyItMatters,
      rfd.keyTradeoff,
      rfd.category,
      ...rfd.specs,
    ]
      .join(' ')
      .toLowerCase()
    return searchable.includes(trimmedQuery)
  })
}

export function getCategoryCounts(records: readonly RfdMeta[]): ReadonlyMap<string, number> {
  const counts = new Map<string, number>()
  for (const rfd of records) {
    counts.set(rfd.category, (counts.get(rfd.category) ?? 0) + 1)
  }
  return counts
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

export function getRfdSourceUrl(fileName: string): string {
  return `${BRAND.repoUrl}/blob/main/decisions/${fileName}`
}

export function getRepoFileUrl(repoRelativePath: string): string {
  const clean = repoRelativePath.replace(/^\/+/, '')
  const mode = clean.endsWith('/') ? 'tree' : 'blob'
  return `${BRAND.repoUrl}/${mode}/main/${clean}`
}
