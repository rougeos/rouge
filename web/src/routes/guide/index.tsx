import type { FC } from 'react'
import { createFileRoute } from '@tanstack/react-router'
import { BRAND } from '../../brand'
import { GuideLayout } from '../../components/guideLayout'
import { getOverviewChapter, interpolateBrand } from '../../content/guide'
import { DEFAULT_LOCALE, useLocale } from '../../i18n'

//
// Component.
//

const GuideIndexPage: FC = () => {
  const { locale } = useLocale()
  const chapter = getOverviewChapter(locale)
  return <GuideLayout chapter={chapter} />
}

export const Route = createFileRoute('/guide/')({
  head: () => {
    const chapter = getOverviewChapter(DEFAULT_LOCALE)
    const title = BRAND.pageTitle('nav.guide')
    const description = interpolateBrand(chapter.summary)

    return {
      meta: [
        { title },
        { name: 'description', content: description },
        { property: 'og:title', content: title },
        { property: 'og:description', content: description },
        { property: 'og:type', content: 'article' },
      ],
    }
  },
  component: GuideIndexPage,
})
