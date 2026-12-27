import type { FC } from 'react'
import { Link, createFileRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { HomeControl } from '../components/home/homeControl'
import { HomeDetails } from '../components/home/homeDetails'
import { HomeHero } from '../components/home/homeHero'
import { HomeHighlights } from '../components/home/homeHighlights'
import { HomeIcon } from '../components/home/homeIcon'
import { HomeRestore } from '../components/home/homeRestore'
import { HomeStorage } from '../components/home/homeStorage'
import { useLocale } from '../i18n'

//
// Props.
//

interface HomePageProps {
  readonly children?: never
}

//
// Style.
//

const Closing = tiwi.section`
  px-6
  py-[clamp(5rem,10vw,10rem)]
  text-center
  [background:radial-gradient(ellipse_75%_88%_at_50%_125%,light-dark(#ffc348,#874400),transparent)]
`

const Title = tiwi.h2`
  text-[clamp(40px,5vw,72px)]
  font-semibold
  leading-[1.04]
  tracking-[-0.045em]
  text-balance
  text-primary
`

const Note = tiwi.p`
  mx-auto
  mt-5
  max-w-[640px]
  text-[clamp(18px,1.6vw,22px)]
  leading-snug
  tracking-[-0.015em]
  text-balance
  text-secondary
`

const Actions = tiwi.div`
  mt-8
  flex
  flex-col
  items-center
  justify-center
  gap-x-7
  gap-y-2
  md:flex-row
  md:flex-wrap
`

const Internal = tiwi(Link)`
  inline-flex
  min-h-12
  items-center
  gap-1
  rounded-full
  font-semibold
  text-primary
  underline-offset-4
  hover:underline
  focus-visible:ring-4
  focus-visible:ring-focus-ring
  rtl:[&_svg]:-scale-x-100

  ${{
    primary: `
      bg-[light-dark(var(--color-accent),var(--color-accent-active))]
      px-6
      hover:bg-[light-dark(#ffc131,#945600)]
      hover:no-underline
    `,
  }}
`

const GitHub = tiwi.a`
  inline-flex
  min-h-12
  items-center
  gap-1
  rounded-lg
  font-medium
  text-secondary
  underline-offset-4
  hover:underline
  focus-visible:ring-4
  focus-visible:ring-focus-ring
  rtl:[&_svg]:-scale-x-100
`

//
// Component.
//

const HomePage: FC<HomePageProps> = () => {
  const { t, localize } = useLocale()

  return (
    <>
      <HomeHero title={t('home.title')} />
      <HomeHighlights title={t('home.highlights.title')} />
      <HomeControl title={t('home.control.title')} />
      <HomeRestore title={t('home.undo.title')} />
      <HomeStorage title={t('home.storage.title')} />
      <HomeDetails title={t('home.more.title')} />

      <Closing>
        <Title>{t('home.closing.title')}</Title>
        <Note>{t('home.closing.body', { brand: BRAND.name })}</Note>
        <Actions>
          <Internal $primary to={localize('/guide')}>{t('home.closing.guide')}</Internal>
          <Internal to={localize('/rfds')}>{t('home.closing.rfds')}<HomeIcon name="next" /></Internal>
          <GitHub href={BRAND.repoUrl}>{t('home.closing.github')}<HomeIcon name="external" /></GitHub>
        </Actions>
      </Closing>
    </>
  )
}

export const Route = createFileRoute('/')({
  component: HomePage,
})
