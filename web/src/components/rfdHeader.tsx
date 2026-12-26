import type { FC } from 'react'
import { Link, createLink } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import { findRfdById, getRepoFileUrl, getUnpublishedRfdSourceUrl } from '../lib/rfds'
import type { RfdMeta } from '../lib/rfds'
import { RfdStatusBadge } from './rfdStatusBadge'

//
// Props.
//

interface RfdHeaderProps {
  readonly rfd: RfdMeta
}

interface RelationRowProps {
  readonly label: string
  readonly ids: readonly string[]
}

//
// Style.
//

const Container = tiwi.header`
  space-y-6
`

const TopNavRow = tiwi.div`
  flex
  flex-wrap
  items-center
  justify-between
  gap-3
`

const BackLink = tiwi(Link)`
  inline-flex
  min-h-10
  items-center
  gap-1.5
  rounded-lg
  px-2
  py-1.5
  -ms-2
  text-xs
  font-medium
  text-secondary
  transition-colors
  hover:bg-fill-1
  hover:text-primary
  sm:min-h-0

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const SourceLink = tiwi.a`
  inline-flex
  min-h-10
  items-center
  gap-1.5
  rounded-lg
  border
  border-line-1
  bg-surface-2
  px-3
  py-1.5
  text-xs
  font-medium
  text-primary
  transition-colors
  hover:bg-fill-2
  sm:min-h-0

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const TitleBlock = tiwi.div`
  space-y-3
`

const IdentityRow = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-2
`

const IdBadge = tiwi.span`
  inline-flex
  items-center
  rounded-md
  border
  border-line-1
  bg-surface-2
  px-2
  py-0.5
  font-mono
  text-code-sm
  font-medium
  tabular-nums
  text-primary
`

const FeaturedBadge = tiwi.span`
  inline-flex
  items-center
  rounded-full
  bg-accent-tint
  px-2.5
  py-0.5
  text-xs
  font-medium
  text-primary
`

const ReadingTimeText = tiwi.span`
  font-mono
  text-code-xs
  tabular-nums
  text-secondary-solid
`

const Title = tiwi.h1`
  text-2xl
  leading-tight
  font-semibold
  text-primary
  sm:text-3xl
  sm:leading-tight
`

const SupersededBanner = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-2
  rounded-xl
  border
  border-notice-line
  bg-notice-fill
  px-4
  py-3
  text-xs
  text-notice-text
`

const MetaCard = tiwi.dl`
  grid
  grid-cols-1
  gap-4
  rounded-2xl
  border
  border-line-0
  bg-surface-2
  p-4
  sm:grid-cols-2
  sm:gap-x-6
  sm:gap-y-4
  sm:p-5
`

const MetaField = tiwi.div`
  min-w-0
  space-y-1

  ${{
    full: `
      sm:col-span-2
    `,
  }}
`

const MetaLabel = tiwi.dt`
  text-xs
  font-medium
  text-secondary-solid
`

const MetaValue = tiwi.dd`
  text-sm
  text-primary
`

const MonoValue = tiwi.dd`
  font-mono
  text-code-sm
  tabular-nums
  text-primary
`

const CategoryAnchor = tiwi.a`
  inline-flex
  items-center
  rounded-md
  text-sm
  text-primary
  underline
  decoration-line-2
  underline-offset-4
  transition-colors
  hover:decoration-accent

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const CategoryLink = createLink(CategoryAnchor)

const PillList = tiwi.dd`
  flex
  flex-wrap
  gap-1.5
  pt-0.5
`

const RfdPillAnchor = tiwi.a`
  inline-flex
  items-center
  rounded-md
  border
  border-line-1
  bg-surface-1
  px-2
  py-0.5
  font-mono
  text-code-xs
  font-medium
  text-primary
  transition-colors
  hover:border-accent
  hover:bg-fill-1

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const RfdPillLink = createLink(RfdPillAnchor)

const ExternalRfdPillLink = tiwi.a`
  inline-flex
  items-center
  gap-1
  rounded-md
  border
  border-line-0
  bg-surface-1
  px-2
  py-0.5
  font-mono
  text-code-xs
  text-secondary
  transition-colors
  hover:border-line-2
  hover:bg-fill-1
  hover:text-primary

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const MissingPill = tiwi.span`
  inline-flex
  items-center
  rounded-md
  border
  border-line-0
  bg-fill-1
  px-2
  py-0.5
  font-mono
  text-code-xs
  text-secondary-solid
`

const SpecPillLink = tiwi.a`
  inline-flex
  max-w-full
  items-center
  rounded-md
  border
  border-line-1
  bg-surface-1
  px-2.5
  py-0.5
  font-mono
  text-code-xs
  text-secondary
  transition-colors
  hover:border-line-2
  hover:bg-fill-1
  hover:text-primary

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const SpecText = tiwi.span`
  truncate
`

//
// Component.
//

const RelationRow: FC<RelationRowProps> = props => {
  const { label, ids } = props
  if (ids.length === 0) {
    return undefined
  }

  return (
    <MetaField $full>
      <MetaLabel>{label}</MetaLabel>
      <PillList>
        {ids.map(targetId => {
          const target = findRfdById(targetId)
          if (target !== undefined) {
            return (
              <RfdPillLink key={targetId} to="/rfds/$id" params={{ id: target.id }} title={target.title}>
                {target.id}
              </RfdPillLink>
            )
          }
          const rawUrl = getUnpublishedRfdSourceUrl(targetId)
          if (rawUrl !== undefined) {
            return (
              <ExternalRfdPillLink key={targetId} href={rawUrl} target="_blank" rel="noreferrer">
                <span>{targetId}</span>
                <span aria-hidden="true">&#8599;</span>
              </ExternalRfdPillLink>
            )
          }
          return <MissingPill key={targetId}>{targetId}</MissingPill>
        })}
      </PillList>
    </MetaField>
  )
}

export const RfdHeader: FC<RfdHeaderProps> = props => {
  const { rfd } = props
  const t = useTranslations()

  return (
    <Container>
      <TopNavRow>
        <BackLink to="/rfds">
          <span aria-hidden="true">&larr;</span>
          <span>{t('rfds.detail.back')}</span>
        </BackLink>

        <SourceLink href={rfd.rawSourceUrl} target="_blank" rel="noreferrer">
          {t('rfds.detail.source')}
        </SourceLink>
      </TopNavRow>

      <TitleBlock>
        <IdentityRow>
          <IdBadge>{rfd.id}</IdBadge>
          <RfdStatusBadge status={rfd.status} />
          {rfd.isFeatured ? <FeaturedBadge>{t('rfds.featured.badge')}</FeaturedBadge> : undefined}
          <ReadingTimeText>{t('rfds.readingMinutes', { minutes: rfd.readingMinutes })}</ReadingTimeText>
        </IdentityRow>
        <Title>{rfd.title}</Title>
      </TitleBlock>

      {rfd.status === 'superseded' ? (
        <SupersededBanner role="note">
          <span>{t('rfds.detail.supersededNotice')}</span>
          {rfd.supersededBy.map(targetId => {
            const target = findRfdById(targetId)
            if (target !== undefined) {
              return (
                <RfdPillLink key={targetId} to="/rfds/$id" params={{ id: target.id }} title={target.title}>
                  {target.id}
                </RfdPillLink>
              )
            }
            const rawUrl = getUnpublishedRfdSourceUrl(targetId)
            if (rawUrl !== undefined) {
              return (
                <ExternalRfdPillLink key={targetId} href={rawUrl} target="_blank" rel="noreferrer">
                  <span>{targetId}</span>
                  <span aria-hidden="true">&#8599;</span>
                </ExternalRfdPillLink>
              )
            }
            return <MissingPill key={targetId}>{targetId}</MissingPill>
          })}
        </SupersededBanner>
      ) : undefined}

      <MetaCard aria-label={t('rfds.detail.metaLabel')}>
        <MetaField>
          <MetaLabel>{t('rfds.detail.date')}</MetaLabel>
          <MonoValue>
            <time dateTime={rfd.date}>{rfd.date}</time>
          </MonoValue>
        </MetaField>

        <MetaField>
          <MetaLabel>{t('rfds.detail.category')}</MetaLabel>
          <MetaValue>
            <CategoryLink to="/rfds" search={{ category: rfd.category }}>
              {rfd.category}
            </CategoryLink>
          </MetaValue>
        </MetaField>

        <RelationRow label={t('rfds.detail.supersedes')} ids={rfd.supersedes} />
        <RelationRow label={t('rfds.detail.supersededBy')} ids={rfd.supersededBy} />
        <RelationRow label={t('rfds.detail.refines')} ids={rfd.refines} />
        <RelationRow label={t('rfds.detail.refinedBy')} ids={rfd.refinedBy} />

        {rfd.specs.length > 0 ? (
          <MetaField $full>
            <MetaLabel>{t('rfds.detail.specs')}</MetaLabel>
            <PillList>
              {rfd.specs.map(spec => (
                <SpecPillLink
                  key={spec}
                  href={getRepoFileUrl(spec)}
                  target="_blank"
                  rel="noreferrer"
                >
                  <SpecText>{spec}</SpecText>
                </SpecPillLink>
              ))}
            </PillList>
          </MetaField>
        ) : undefined}
      </MetaCard>
    </Container>
  )
}
