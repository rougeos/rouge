import type { FC } from 'react'
import { createLink } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { useTranslations, type MessageKey } from '../i18n'
import {
  findRfdById,
  formatRfdId,
  getRelatedRfds,
  getRepoFileUrl,
  getUnpublishedRfdSourceUrl,
} from '../lib/rfds'
import type { RfdMeta } from '../lib/rfds'

//
// Constants.
//

const SPEC_TITLES: Readonly<Record<string, MessageKey | undefined>> = {
  'specs/00-vision.md': 'rfds.spec.00',
  'specs/01-base-system.md': 'rfds.spec.01',
  'specs/02-desktop-environment.md': 'rfds.spec.02',
  'specs/03-app-model.md': 'rfds.spec.03',
  'specs/04-state-model.md': 'rfds.spec.04',
  'specs/05-agent-runtime.md': 'rfds.spec.05',
  'specs/07-from-source-base.md': 'rfds.spec.07',
  'specs/08-base-build.md': 'rfds.spec.08',
  'specs/09-agent-safety-snapshots.md': 'rfds.spec.09',
  'specs/10-reactive-data.md': 'rfds.spec.10',
  'specs/13-app-framework.md': 'rfds.spec.13',
  'specs/15-desktop-guarantees.md': 'rfds.spec.15',
  'specs/17-first-party-apps.md': 'rfds.spec.17',
  'specs/20-backup.md': 'rfds.spec.20',
  'specs/23-accounts-build.md': 'rfds.spec.23',
  'specs/29-image-layers.md': 'rfds.spec.29',
}

//
// Props.
//

interface RfdReferencesProps {
  readonly rfd: RfdMeta
  readonly isInRail?: boolean
}

//
// Style.
//

const Links = tiwi.dl`
  flex
  flex-wrap
  gap-x-8
  gap-y-4
  text-xs
  leading-relaxed

  ${{
    rail: `
      flex-col
      gap-y-5
    `,
  }}
`

const Group = tiwi.div`
  flex
  flex-wrap
  gap-x-3
  gap-y-1
  items-baseline
  min-w-0

  ${{
    rail: `
      flex-col
    `,
  }}
`

const Label = tiwi.dt`
  rfd-muted
  font-medium
`

const Values = tiwi.dd`
  flex
  flex-wrap
  gap-x-3
  gap-y-1.5
  max-w-full

  ${{
    vertical: `
      flex-col
    `,
  }}
`

const DecisionLink = createLink(tiwi.a`
  rfd-action
  rfd-focus
  font-mono
  tabular-nums
  font-medium
`)

const ExternalLink = tiwi.a`
  rfd-action
  rfd-focus
  font-medium
  break-words
`

//
// Component.
//

export const RfdReferences: FC<RfdReferencesProps> = props => {
  const { rfd, isInRail } = props
  const t = useTranslations()
  const related = getRelatedRfds(rfd)
  const history = [
    { label: t('rfds.detail.supersedes'), ids: rfd.supersedes },
    { label: t('rfds.detail.supersededBy'), ids: rfd.supersededBy },
    { label: t('rfds.detail.refines'), ids: rfd.refines },
    { label: t('rfds.detail.refinedBy'), ids: rfd.refinedBy },
  ]

  return (
    <Links $rail={isInRail} aria-label={t('rfds.detail.references')}>
      {related.length > 0 ? (
        <Group $rail={isInRail}>
          <Label>{t('rfds.detail.related')}</Label>
          <Values>
            {related.map(target => (
              <DecisionLink key={target.id} to="/rfds/$id" params={{ id: target.id }} title={target.title}>
                {formatRfdId(target.id)}
              </DecisionLink>
            ))}
          </Values>
        </Group>
      ) : undefined}
      {rfd.specs.length > 0 ? (
        <Group $rail={isInRail}>
          <Label>{t('rfds.detail.specs')}</Label>
          <Values $vertical={isInRail}>
            {rfd.specs.map(spec => {
              const key = SPEC_TITLES[spec]
              return (
                <ExternalLink key={spec} href={getRepoFileUrl(spec)} target="_blank" rel="noreferrer">
                  {key ? t(key) : spec}
                  <span aria-hidden="true"> ↗</span>
                </ExternalLink>
              )
            })}
          </Values>
        </Group>
      ) : undefined}
      {history.map(({ label, ids }) => ids.length > 0 ? (
        <Group key={label} $rail={isInRail}>
          <Label>{label}</Label>
          <Values>
            {ids.map(id => {
              const target = findRfdById(id)
              if (target) {
                return (
                  <DecisionLink key={id} to="/rfds/$id" params={{ id }} title={target.title}>
                    {formatRfdId(id)}
                  </DecisionLink>
                )
              }
              const href = getUnpublishedRfdSourceUrl(id)
              return href ? (
                <ExternalLink key={id} href={href} target="_blank" rel="noreferrer">
                  {formatRfdId(id)}
                  <span aria-hidden="true"> ↗</span>
                </ExternalLink>
              ) : undefined
            })}
          </Values>
        </Group>
      ) : undefined)}
    </Links>
  )
}
