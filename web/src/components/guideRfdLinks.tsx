import type { FC } from 'react'
import { createLink } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { useTranslations } from '../i18n'
import { findRfdById } from '../lib/rfds'

//
// Props.
//

interface GuideRfdLinksProps {
  readonly ids: readonly string[]
  readonly label?: string
  readonly isCompact?: boolean
}

//
// Style.
//

const Container = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-2

  ${{
    compact: `
      gap-1.5
    `,
  }}
`

const GroupLabel = tiwi.span`
  text-xs
  font-medium
  text-secondary-solid
  me-1
`

const PillAnchor = tiwi.a`
  inline-flex
  items-center
  gap-1.5
  rounded-md
  border
  border-line-1
  bg-surface-1
  px-2
  py-0.5
  font-mono
  text-code-xs
  font-medium
  tabular-nums
  text-primary
  transition-colors
  hover:border-accent
  hover:bg-fill-1

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

const PillLink = createLink(PillAnchor)

const PillDot = tiwi.span`
  h-1.5
  w-1.5
  shrink-0
  rounded-full
  bg-accent
`

const FallbackPill = tiwi.span`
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
  tabular-nums
  text-secondary-solid
`

//
// Component.
//

export const GuideRfdLinks: FC<GuideRfdLinksProps> = props => {
  const { ids, label, isCompact } = props
  const t = useTranslations()

  if (ids.length === 0) {
    return undefined
  }

  return (
    <Container $compact={isCompact} aria-label={label ?? t('guide.rfds.sectionLabel')}>
      {label !== undefined ? <GroupLabel>{label}</GroupLabel> : undefined}
      {ids.map(rawId => {
        const record = findRfdById(rawId)
        if (record === undefined) {
          return <FallbackPill key={rawId}>{rawId}</FallbackPill>
        }
        return (
          <PillLink
            key={record.id}
            to="/rfds/$id"
            params={{ id: record.id }}
            title={`${record.id}: ${record.title}`}
          >
            <PillDot aria-hidden="true" />
            <span>{record.id}</span>
          </PillLink>
        )
      })}
    </Container>
  )
}
