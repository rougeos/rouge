import { createFileRoute, notFound, redirect } from '@tanstack/react-router'
import type { ChapterId } from '../components/guide/chapters'

// Keep links to the original chapters pointing at the relevant demonstration.
const CHAPTER_LINKS = new Map<string, ChapterId | ''>([
  ['overview', ''],
  ['three-folders', 'home'],
  ['accounts', 'home'],
  ['apps', 'desktop'],
  ['updates', 'updates'],
  ['backup', 'snapshots'],
  ['containers', 'agents'],
  ['agents', 'agents'],
])

export const Route = createFileRoute('/guide_/$slug')({
  beforeLoad: ({ params }) => {
    const hash = CHAPTER_LINKS.get(params.slug)
    if (hash === undefined) {
      throw notFound()
    }
    throw redirect({ to: '/guide', hash, replace: true })
  },
})
