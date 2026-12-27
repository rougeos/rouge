export const CHAPTERS = [
  { id: 'desktop', page: 4 },
  { id: 'files', page: 8 },
  { id: 'home', page: 10 },
  { id: 'safety', page: 12 },
  { id: 'rewind', page: 14 },
  { id: 'agents', page: 16 },
  { id: 'keys', page: 18 },
] as const

export const LAST_PAGE = 19

export function chapterFor(page: number) {
  return CHAPTERS.filter(chapter => chapter.page <= page).at(-1)
}
