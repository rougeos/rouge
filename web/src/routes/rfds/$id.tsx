import type { FC } from 'react'
import { Link, createFileRoute, notFound } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { Eyebrow } from '../../components/eyebrow'
import { RfdAtAGlance } from '../../components/rfdAtAGlance'
import { RfdHeader } from '../../components/rfdHeader'
import { RfdPagination } from '../../components/rfdPagination'
import { RfdRail } from '../../components/rfdRail'
import { RfdProse } from '../../components/rfdProse'
import { SectionContainer } from '../../components/sectionContainer'
import { useTranslations } from '../../i18n'

//
// Props.
//

//
// Style.
//

const Article = tiwi.article`
  rfd-journal
`

const Frame = tiwi.div`
  rfd-frame
  pb-16
  lg:pb-20
`

const ReadingLayout = tiwi.div`
  mt-12
  grid
  grid-cols-[minmax(0,1fr)]
  lg:mt-16
  lg:grid-cols-[minmax(0,1fr)_16rem]
  lg:gap-16
  xl:gap-24
`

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

const RfdDetailPage: FC = () => {
  const { rfd, html, headings, adjacent } = Route.useLoaderData()

  return (
    <Article>
      <RfdHeader rfd={rfd} />
      <Frame>
        <RfdAtAGlance rfd={rfd} />
        <ReadingLayout>
          <RfdProse html={html} />
          <RfdRail key={rfd.id} rfd={rfd} headings={headings} />
        </ReadingLayout>
        <RfdPagination previous={adjacent.previous} next={adjacent.next} />
      </Frame>
    </Article>
  )
}

const RfdNotFoundView: FC = () => {
  const t = useTranslations()
  const { id } = Route.useParams()

  return (
    <SectionContainer width="narrow" spacing="hero">
      <NotFoundStack>
        <Eyebrow>{t('rfds.notFound.eyebrow')}</Eyebrow>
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
    const { findRfdByParam, getAdjacentRfds, loadRfdBody } = await import('../../lib/rfds')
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
    const { rfd } = loaderData
    const title = `${rfd.id}: ${rfd.title} — ${BRAND.name}`
    const description = rfd.tldr.length > 0 ? rfd.tldr : rfd.title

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
