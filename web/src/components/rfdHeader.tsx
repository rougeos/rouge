import type { FC } from 'react'
import { createLink } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { useTranslations, type MessageKey } from '../i18n'
import { formatRfdArea, formatRfdId, getRepoFileUrl, type RfdMeta } from '../lib/rfds'
import { SiteArrow } from './siteArrow'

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

interface RfdHeaderProps {
  readonly rfd: RfdMeta
}

//
// Style.
//

const Links = tiwi.div`
  flex
  flex-wrap
  items-center
  justify-between
  gap-x-2
  text-xs
  font-medium
  text-secondary
`

const Back = createLink(tiwi.a`
  site-focus
  inline-flex
  min-h-11
  items-center
  gap-2
  hover:text-primary
`)

const Source = tiwi.a`
  site-focus
  inline-flex
  min-h-11
  items-center
  gap-1
  hover:text-primary
`

const NumberText = tiwi.p`
  mt-6
  font-mono
  text-sm
  font-medium
  [color:var(--color-accent)]
  sm:mt-10
  sm:text-base
`

const Title = tiwi.h1`
  mt-3
  mb-7
  text-[clamp(2.25rem,5vw,4rem)]
  leading-[1.06]
  font-semibold
  tracking-[-0.055em]
  text-balance
  text-primary
  sm:mb-10
`

const Metadata = tiwi.dl`
  grid
  grid-cols-2
  gap-x-3
  gap-y-4
  border-y
  border-line-1
  py-5
  text-xs
  font-medium
  leading-snug
  text-primary
  min-[380px]:grid-cols-[auto_auto_auto_auto]
  sm:gap-x-7
  sm:text-sm
  lg:grid-cols-[repeat(4,auto)_1fr]
  lg:gap-x-14
`

const Label = tiwi.dt`
  mb-1
  text-[12px]
  font-normal
  text-secondary
  sm:mb-1.5
  sm:text-xs
`

const DateText = tiwi.time`
  tabular-nums
`

const Area = createLink(tiwi.a`
  site-focus
  underline-offset-4
  decoration-accent
  hover:underline
`)

const References = tiwi.div`
  max-lg:col-span-full
`

const Specs = tiwi.dd`
  flex
  flex-wrap
  gap-x-4
  gap-y-1
`

const Spec = tiwi.a`
  site-focus
  inline-flex
  items-center
  gap-0.5
  underline-offset-4
  decoration-accent
  hover:underline
  [overflow-wrap:anywhere]
`

//
// Component.
//

export const RfdHeader: FC<RfdHeaderProps> = props => {
  const { rfd } = props
  const t = useTranslations()

  return (
    <header>
      <Links>
        <Back to="/rfds">
          <SiteArrow direction="start" />
          {t('rfds.detail.back')}
        </Back>
        <Source href={rfd.rawSourceUrl} target="_blank" rel="noreferrer">
          {t('rfds.detail.source')}
          <SiteArrow direction="external" />
        </Source>
      </Links>
      <NumberText>{formatRfdId(rfd.id)}</NumberText>
      <Title>{rfd.title}</Title>
      <Metadata aria-label={t('rfds.detail.metaLabel')}>
        <div>
          <Label>{t('rfds.detail.status')}</Label>
          <dd>{t(`rfds.status.${rfd.status}`)}</dd>
        </div>
        <div>
          <Label>{t('rfds.detail.date')}</Label>
          <dd><DateText dateTime={rfd.date}>{rfd.date}</DateText></dd>
        </div>
        <div>
          <Label>{t('rfds.detail.category')}</Label>
          <dd><Area to="/rfds" search={{ category: rfd.category }}>{formatRfdArea(rfd.category)}</Area></dd>
        </div>
        {rfd.decidedBy ? (
          <div>
            <Label>{t('rfds.detail.decidedBy')}</Label>
            <dd>{rfd.decidedBy === 'owner' ? t('rfds.detail.owner') : rfd.decidedBy}</dd>
          </div>
        ) : undefined}
        {rfd.specs.length ? (
          <References>
            <Label>{t('rfds.detail.specs')}</Label>
            <Specs>
              {rfd.specs.map(spec => {
                const key = SPEC_TITLES[spec]
                return (
                  <Spec key={spec} href={getRepoFileUrl(spec)} target="_blank" rel="noreferrer">
                    {key ? t(key) : spec}
                    <SiteArrow direction="external" />
                  </Spec>
                )
              })}
            </Specs>
          </References>
        ) : undefined}
      </Metadata>
    </header>
  )
}
