import type { FC } from 'react'
import { createLink, createFileRoute, notFound } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { RfdAtAGlance } from '../../components/rfdAtAGlance'
import { RfdHeader } from '../../components/rfdHeader'
import { RfdPagination } from '../../components/rfdPagination'
import { RfdRail } from '../../components/rfdRail'
import { RfdProse } from '../../components/rfdProse'
import { SectionContainer } from '../../components/sectionContainer'
import { useTranslations } from '../../i18n'
import { formatRfdId, getRelatedRfds } from '../../lib/rfds'

//
// Style.
//

const Article = tiwi.article`
  site-frame
  pt-3
  pb-16
  sm:pt-6
  lg:pb-20
`

const ReadingLayout = tiwi.div`
  mt-8
  grid
  grid-cols-[minmax(0,1fr)]
  lg:mt-12
  lg:grid-cols-[minmax(0,66ch)_minmax(12rem,1fr)]
  lg:gap-16
  xl:gap-24
  text-[17px]
`

const Essay = tiwi.div`
  min-w-0
  max-w-[66ch]
`

const Related = tiwi.nav`
  mt-10
  flex
  flex-wrap
  items-baseline
  gap-x-4
  gap-y-2
  text-sm
  text-secondary
`

const Citation = createLink(tiwi.a`
  site-focus
  font-mono
  [color:var(--color-accent)]
  hover:underline
  underline-offset-4
`)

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

const BackLink = createLink(tiwi.a`
  site-focus
  text-sm
  font-medium
  underline
  decoration-accent
  underline-offset-4
`)

//
// Component.
//

const RfdDetailPage: FC = () => {
  const { rfd, html, headings, adjacent } = Route.useLoaderData()
  const t = useTranslations()
  const related = getRelatedRfds(rfd)

  return (
    <Article>
      <RfdHeader rfd={rfd} />
      <ReadingLayout>
        <Essay>
          <RfdAtAGlance rfd={rfd} />
          <RfdProse html={html} />
          {related.length ? (
            <Related aria-label={t('rfds.detail.related')}>
              {t('rfds.detail.related')}
              {related.map(target => (
                <Citation key={target.id} to="/rfds/$id" params={{ id: formatRfdId(target.id) }} title={target.title}>
                  {formatRfdId(target.id)}
                </Citation>
              ))}
            </Related>
          ) : undefined}
        </Essay>
        <RfdRail key={rfd.id} headings={headings} />
      </ReadingLayout>
      <RfdPagination previous={adjacent.previous} next={adjacent.next} />
    </Article>
  )
}

const RfdNotFoundView: FC = () => {
  const t = useTranslations()
  const { id } = Route.useParams()

  return (
    <SectionContainer width="narrow" spacing="hero">
      <NotFoundStack>
        <NotFoundTitle>{t('rfds.notFound.title')}</NotFoundTitle>
        <NotFoundDescription>
          {t('rfds.notFound.description', { id, brand: BRAND.name })}
        </NotFoundDescription>
        <div>
          <BackLink to="/rfds">{t('rfds.notFound.backToArchive')}</BackLink>
        </div>
      </NotFoundStack>
    </SectionContainer>
  )
}

export const Route = createFileRoute('/rfds/$id')({
  loader: async ({ params }) => {
    const { findRfdByParam, formatRfdId, getAdjacentRfds, loadRfdBody } = await import('../../lib/rfds')
    const rfd = findRfdByParam(params.id)
    if (rfd === undefined) {
      throw notFound()
    }
    const body = await loadRfdBody(rfd.id)
    if (body === undefined) {
      throw notFound()
    }
    return {
      rfd,
      displayId: formatRfdId(rfd.id),
      html: body.html,
      headings: body.headings,
      adjacent: getAdjacentRfds(rfd.id),
    }
  },
  head: ({ loaderData }) => {
    if (loaderData === undefined) {
      return {
        meta: [{ title: BRAND.pageTitle('rfds.notFound.title') }],
      }
    }
    const { rfd, displayId } = loaderData
    const title = `${displayId} · ${rfd.title} — ${BRAND.name}`
    const description = rfd.summary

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
  component: RfdDetailPage,
  notFoundComponent: RfdNotFoundView,
})
