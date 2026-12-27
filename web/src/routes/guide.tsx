import { createFileRoute } from '@tanstack/react-router'
import { BRAND } from '../brand'
import { Booklet } from '../components/guide/booklet'
import { LAST_PAGE } from '../components/guide/chapters'

interface GuideSearch {
  readonly page?: number
}

export const Route = createFileRoute('/guide')({
  validateSearch: (search): GuideSearch => {
    const page = search.page
    return typeof page === 'number' && Number.isInteger(page) && page >= 2 && page <= LAST_PAGE
      ? { page }
      : { page: undefined }
  },
  head: () => ({
    meta: [{ title: BRAND.pageTitle('nav.guide') }],
  }),
  component: Booklet,
})
