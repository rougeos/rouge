import type { FC } from 'react'
import { createFileRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'

//
// Constants.
//

const PILLARS = [
  {
    title: 'Immutable base',
    summary: 'Built from source with pinned inputs, verified on disk, and updated as an atomic image.',
  },
  {
    title: 'Rust desktop',
    summary: 'A Wayland desktop environment and app framework designed for responsiveness and quiet craft.',
  },
  {
    title: 'Agent workspaces',
    summary: 'Containerized development environments and isolated desktops backed by continuous snapshots.',
  },
] as const

//
// Style.
//

const Page = tiwi.main`
  mx-auto
  flex
  min-h-screen
  max-w-3xl
  flex-col
  justify-between
  px-6
  py-16
`

const HeroSection = tiwi.section`
  space-y-8
`

const StatusBadge = tiwi.div`
  inline-flex
  items-center
  gap-2
  px-3
  py-1

  rounded-full
  border
  border-line-1
  bg-surface-2

  text-xs
  font-medium
  text-secondary
`

const StatusDot = tiwi.span`
  h-2
  w-2
  rounded-full
  bg-accent
`

const Intro = tiwi.div`
  space-y-4
`

const Heading = tiwi.h1`
  text-4xl
  font-semibold
  tracking-tight
  text-primary
`

const Tagline = tiwi.p`
  max-w-2xl
  text-lg
  leading-relaxed
  text-secondary
`

const Description = tiwi.p`
  max-w-2xl
  text-sm
  leading-relaxed
  text-secondary
`

const Actions = tiwi.div`
  flex
  flex-wrap
  items-center
  gap-3
`

const ActionLink = tiwi.a`
  inline-flex
  items-center
  px-4
  py-2
  rounded-lg

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring

  ${{
    $defaultVariants: {
      intent: 'primary',
    },
    intent: {
      primary: `
        bg-inverse
        text-sm
        font-medium
        text-on-inverse
        transition-opacity
        hover:opacity-85
      `,
      secondary: `
        border
        border-line-1
        bg-surface-2
        font-mono
        text-xs
        text-primary
        transition-colors
        hover:bg-fill-2
      `,
    },
  }}
`

const PillarGrid = tiwi.div`
  grid
  gap-4
  pt-4
  sm:grid-cols-3
`

const PillarCard = tiwi.article`
  space-y-2
  rounded-xl
  border
  border-line-0
  bg-surface-2
  p-4
`

const PillarTitle = tiwi.h2`
  text-sm
  font-semibold
  text-primary
`

const PillarSummary = tiwi.p`
  text-xs
  leading-relaxed
  text-secondary
`

const Footer = tiwi.footer`
  mt-16
  flex
  flex-wrap
  items-center
  justify-between
  gap-4
  border-t
  border-line-0
  pt-6
  text-xs
  text-tertiary
`

const StackNote = tiwi.span`
  font-mono
`

//
// Component.
//

const HomePage: FC = () => {
  return (
    <Page>
      <HeroSection>
        <StatusBadge>
          <StatusDot aria-hidden="true" />
          <span>Early development</span>
        </StatusBadge>

        <Intro>
          <Heading>{BRAND.name}</Heading>
          <Tagline>{BRAND.tagline}</Tagline>
          <Description>{BRAND.description}</Description>
        </Intro>

        <Actions>
          <ActionLink $intent="primary" href={BRAND.repoUrl} target="_blank" rel="noreferrer">
            View source on GitHub
          </ActionLink>
          <ActionLink $intent="secondary" href="/api/health">
            GET /api/health
          </ActionLink>
        </Actions>

        <PillarGrid>
          {PILLARS.map(pillar => (
            <PillarCard key={pillar.title}>
              <PillarTitle>{pillar.title}</PillarTitle>
              <PillarSummary>{pillar.summary}</PillarSummary>
            </PillarCard>
          ))}
        </PillarGrid>
      </HeroSection>

      <Footer>
        <span>
          {BRAND.name} &middot; {BRAND.domain}
        </span>
        <StackNote>TanStack Start &middot; Cloudflare Workers</StackNote>
      </Footer>
    </Page>
  )
}

export const Route = createFileRoute('/')({
  component: HomePage,
})
