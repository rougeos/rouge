import {BRAND} from "../brand";
import {
  RFD_CATEGORIES,
  RFD_COUNTS,
  RFD_INDEX,
  RFD_REPO_URL_PLACEHOLDER,
} from "../generated/rfdIndex";
import type {RfdMeta, RfdStatus, RfdStatusCounts} from "../generated/rfdIndex";

export type {RfdMeta, RfdStatus, RfdStatusCounts};
export {RFD_CATEGORIES, RFD_COUNTS, RFD_INDEX};

export type RfdStatusFilterValue = "all" | RfdStatus;

export interface RfdFilterCriteria {
  readonly query: string;
  readonly status: RfdStatusFilterValue;
  readonly category: string;
}

export interface RfdAdjacent {
  readonly previous: RfdMeta | undefined;
  readonly next: RfdMeta | undefined;
}

const RFD_BY_ID = new Map<string, RfdMeta>(RFD_INDEX.map(rfd => [rfd.id, rfd]));
const RFD_INDEX_BY_ID = new Map<string, number>(
  RFD_INDEX.map((rfd, index) => [rfd.id, index])
);

const rfdBodyModules = import.meta.glob<{readonly html: string}>(
  "../generated/rfds/*.ts"
);

export function normalizeRfdId(raw: string): string | undefined {
  const trimmed = raw.trim();
  const match = trimmed.match(/^[dD]?0*(\d+)$/);
  if (!match) {
    return undefined;
  }
  const num = Number.parseInt(match[1], 10);
  if (!Number.isFinite(num) || num <= 0) {
    return undefined;
  }
  return `D${num}`;
}

export function findRfdById(id: string): RfdMeta | undefined {
  return RFD_BY_ID.get(id);
}

export function findRfdByParam(param: string): RfdMeta | undefined {
  const normalized = normalizeRfdId(param);
  if (normalized === undefined) {
    return undefined;
  }
  return RFD_BY_ID.get(normalized);
}

export function getAdjacentRfds(id: string): RfdAdjacent {
  const index = RFD_INDEX_BY_ID.get(id);
  if (index === undefined) {
    return {previous: undefined, next: undefined};
  }
  return {
    previous: index > 0 ? RFD_INDEX[index - 1] : undefined,
    next: index + 1 < RFD_INDEX.length ? RFD_INDEX[index + 1] : undefined,
  };
}

export function isValidRfdStatusFilter(
  value: string
): value is RfdStatusFilterValue {
  return (
    value === "all" ||
    value === "decided" ||
    value === "refined" ||
    value === "superseded" ||
    value === "reversed"
  );
}

export function filterRfds(
  records: readonly RfdMeta[],
  criteria: RfdFilterCriteria
): readonly RfdMeta[] {
  const {query, status, category} = criteria;
  const trimmedQuery = query.trim().toLowerCase();
  const normalizedQueryId =
    trimmedQuery.length > 0 ? normalizeRfdId(trimmedQuery) : undefined;

  return records.filter(rfd => {
    if (status !== "all" && rfd.status !== status) {
      return false;
    }
    if (category.length > 0 && rfd.category !== category) {
      return false;
    }
    if (trimmedQuery.length === 0) {
      return true;
    }
    if (normalizedQueryId !== undefined && rfd.id === normalizedQueryId) {
      return true;
    }
    const searchable = [
      rfd.id,
      rfd.slug,
      rfd.title,
      rfd.summary,
      rfd.category,
      rfd.decidedBy,
      ...rfd.specs,
    ]
      .join(" ")
      .toLowerCase();
    return searchable.includes(trimmedQuery);
  });
}

export function getCategoryCounts(
  records: readonly RfdMeta[]
): ReadonlyMap<string, number> {
  const counts = new Map<string, number>();
  for (const rfd of records) {
    counts.set(rfd.category, (counts.get(rfd.category) ?? 0) + 1);
  }
  return counts;
}

export async function loadRfdBodyHtml(id: string): Promise<string | undefined> {
  const loader = rfdBodyModules[`../generated/rfds/${id}.ts`];
  if (loader === undefined) {
    return undefined;
  }
  const mod = await loader();
  return mod.html.replaceAll(RFD_REPO_URL_PLACEHOLDER, BRAND.repoUrl);
}

export function getRfdSourceUrl(fileName: string): string {
  return `${BRAND.repoUrl}/blob/main/decisions/${fileName}`;
}

export function getRepoFileUrl(repoRelativePath: string): string {
  const clean = repoRelativePath.replace(/^\/+/, "");
  const mode = clean.endsWith("/") ? "tree" : "blob";
  return `${BRAND.repoUrl}/${mode}/main/${clean}`;
}
