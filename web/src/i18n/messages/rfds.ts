import {createRouteTranslations} from "../localeProvider";

const en = {
  "rfds.eyebrow": "Architecture records",
  "rfds.title": "RFDs",
  "rfds.cta.repo": "View source on GitHub",
  "rfds.stats.total": "{count} records",
  "rfds.stats.decided": "{count} decided",
  "rfds.stats.refined": "{count} refined",
  "rfds.stats.superseded": "{count} superseded",
  "rfds.status.all": "All",
  "rfds.status.decided": "Decided",
  "rfds.status.refined": "Refined",
  "rfds.status.superseded": "Superseded",
  "rfds.status.reversed": "Reversed",
  "rfds.filter.searchLabel": "Search decision records",
  "rfds.filter.searchPlaceholder":
    "Search by ID, title, or topic (e.g. D18, Flatpak, sleep)…",
  "rfds.filter.clearSearch": "Clear search",
  "rfds.filter.statusGroup": "Filter by status",
  "rfds.filter.categoryLabel": "Filter by area",
  "rfds.filter.allCategories": "All areas",
  "rfds.filter.resultsCount": "Showing {shown} of {total} records",
  "rfds.filter.reset": "Reset filters",
  "rfds.empty.title": "No matching records",
  "rfds.empty.description":
    "No decision records match your current search or filters.",
  "rfds.detail.back": "All RFDs",
  "rfds.detail.source": "View source on GitHub",
  "rfds.detail.metaLabel": "Decision record metadata",
  "rfds.detail.status": "Status",
  "rfds.detail.date": "Date",
  "rfds.detail.decidedBy": "Decided by",
  "rfds.detail.category": "Area",
  "rfds.detail.supersedes": "Supersedes",
  "rfds.detail.supersededBy": "Superseded by",
  "rfds.detail.refines": "Refines",
  "rfds.detail.refinedBy": "Refined by",
  "rfds.detail.specs": "Related specs",
  "rfds.detail.supersededNotice":
    "This decision has been superseded by a newer record.",
  "rfds.detail.previous": "Previous RFD",
  "rfds.detail.next": "Next RFD",
  "rfds.detail.paginationNav": "Adjacent decision records",
  "rfds.notFound.eyebrow": "404",
  "rfds.notFound.description":
    'No architecture decision record matches "{id}" in {brand}.',
  "rfds.notFound.backToArchive": "Browse all RFDs",
} as const;

export type RfdsKey = keyof typeof en;
export const useRfdsTranslations = createRouteTranslations({en});
