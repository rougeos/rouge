import type { FC } from 'react'
import { Link, createFileRoute, notFound, redirect } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { Eyebrow } from '../../components/eyebrow'
import { GuideLayout } from '../../components/guideLayout'
import { SectionContainer } from '../../components/sectionContainer'
import {
  OVERVIEW_SLUG,
  findGuideChapter,
  interpolateBrand,
} from '../../content/guide'
import { DEFAULT_LOCALE, useLocale } from '../../i18n'

//
// Style.
//

const NotFoundStack = tiwi.div`
  space-y-5
`

const NotFoundTitle = tiwi.h1`
  text-3xl
  font-semibold
  text-primary
  sm:text-4xl
`

const NotFoundDescription = tiwi.p`
  max-w-lg
  text-base
  leading-relaxed
  text-secondary
`

const BackLink = tiwi(Link)`
  inline-flex
  min-h-11
  items-center
  rounded-lg
  bg-inverse
  px-4
  py-2.5
  text-sm
  font-medium
  text-on-inverse
  transition-opacity
  hover:opacity-85
  sm:min-h-0

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

//
// Component.
//

const GuideChapterPage: FC = () => {
  const { locale } = useLocale()
  const { slug } = Route.useParams()
  const chapter = findGuideChapter(locale, slug)

  if (chapter === undefined) {
    return <GuideNotFoundView />
  }

  return <GuideLayout chapter={chapter} />
}

const GuideNotFoundView: FC = () => {
  const { t, localize } = useLocale()
  const { slug } = Route.useParams()

  return (
    <SectionContainer width="narrow" spacing="hero">
      <NotFoundStack>
        <Eyebrow>{t('guide.notFound.eyebrow')}</Eyebrow>
        <NotFoundTitle>{t('guide.notFound.title')}</NotFoundTitle>
        <NotFoundDescription>
          {t('guide.notFound.description', { slug, brand: BRAND.name })}
        </NotFoundDescription>
        <div>
          <BackLink to={localize('/guide')}>{t('guide.notFound.backToGuide')}</BackLink>
        </div>
      </NotFoundStack>
    </SectionContainer>
  )
}

export const Route = createFileRoute('/guide/$slug')({
  loader: ({ params }) => {
    const normalized = params.slug.trim().toLowerCase()
    if (normalized === OVERVIEW_SLUG) {
      throw redirect({ to: '/guide', replace: true })
    }
    const chapter = findGuideChapter(DEFAULT_LOCALE, normalized)
    if (chapter === undefined) {
      throw notFound()
    }
    return { chapter }
  },
  head: ({ loaderData }) => {
    if (loaderData === undefined) {
      return {
        meta: [{ title: BRAND.pageTitle('guide.notFound.title') }],
      }
    }
    const { chapter } = loaderData
    const title = `${interpolateBrand(chapter.title)} — ${BRAND.pageTitle('nav.guide')}`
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
  component: GuideChapterPage,
  notFoundComponent: GuideNotFoundView,
})
