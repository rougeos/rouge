import { BRAND } from '../../brand'
import type { Locale } from '../../i18n'
import { EN_GUIDE_CHAPTERS } from './en'
import type {
  GuideCallout,
  GuideCalloutTone,
  GuideChapter,
  GuideChapterStatus,
  GuideDiagramKind,
  GuideKeyPoint,
  GuideSectionData,
} from './types'

export type {
  GuideCallout,
  GuideCalloutTone,
  GuideChapter,
  GuideChapterStatus,
  GuideDiagramKind,
  GuideKeyPoint,
  GuideSectionData,
}

export interface GuideAdjacent {
  readonly previous: GuideChapter | undefined
  readonly next: GuideChapter | undefined
}

const GUIDE_CATALOGS: Record<Locale, readonly GuideChapter[]> = {
  en: EN_GUIDE_CHAPTERS,
}

export const OVERVIEW_SLUG = 'overview'

export function interpolateBrand(text: string): string {
  return text.replaceAll('{brand}', BRAND.name)
}

export function getGuideChapters(locale: Locale): readonly GuideChapter[] {
  return GUIDE_CATALOGS[locale] ?? EN_GUIDE_CHAPTERS
}

export function getGuideChapterPath(slug: string): string {
  if (slug === OVERVIEW_SLUG) {
    return '/guide'
  }
  return `/guide/${slug}`
}

export function findGuideChapter(locale: Locale, slug: string): GuideChapter | undefined {
  const normalized = slug.trim().toLowerCase()
  return getGuideChapters(locale).find(chapter => chapter.slug === normalized)
}

export function getOverviewChapter(locale: Locale): GuideChapter {
  const chapters = getGuideChapters(locale)
  return chapters[0]
}

export function getAdjacentGuideChapters(locale: Locale, slug: string): GuideAdjacent {
  const chapters = getGuideChapters(locale)
  const index = chapters.findIndex(chapter => chapter.slug === slug)
  if (index === -1) {
    return { previous: undefined, next: undefined }
  }
  return {
    previous: index > 0 ? chapters[index - 1] : undefined,
    next: index + 1 < chapters.length ? chapters[index + 1] : undefined,
  }
}
