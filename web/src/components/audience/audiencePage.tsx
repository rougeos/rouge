import type { FC, ReactNode } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { AUDIENCES, BRAND } from '../../brand'
import { useLocale } from '../../i18n'
import type { MessageKey } from '../../i18n'
import { AudienceIcon } from './audienceIcon'
import type { AudienceIconProps } from './audienceIcon'

//
// Props.
//

interface AudiencePageProps {
  readonly audience: keyof typeof AUDIENCES
  readonly hero: ReactNode
  readonly heading: MessageKey
  readonly details: readonly {
    readonly icon: AudienceIconProps['name']
    readonly title: MessageKey
    readonly body: MessageKey
  }[]
  readonly children: ReactNode
}

//
// Style.
//

const Page = tiwi.article`
  audience-page
  text-primary
  [overflow-wrap:anywhere]
`

const Inner = tiwi.section`
  mx-auto
  w-[90%]
  max-w-[1120px]
  py-16
  sm:py-24
  lg:py-32
`

const Title = tiwi.h2`
  mb-9
  text-balance
  text-[clamp(38px,5vw,60px)]
  leading-[1.05]
  font-[650]
  tracking-[-0.055em]
  sm:mb-14
`

const Features = tiwi.div`
  grid
  gap-x-6
  gap-y-14
  md:grid-cols-12
  lg:gap-y-20
`

const More = tiwi.div`
  bg-fill-1
`

const Details = tiwi.ul`
  grid
  gap-x-12
  gap-y-10
  sm:grid-cols-2
  md:grid-cols-3
  lg:gap-x-16
  lg:gap-y-16
`

const Detail = tiwi.li`
  text-[17px]
  leading-[1.5]
  tracking-[-0.012em]
  text-secondary
`

const IconTile = tiwi.div`
  audience-tile
  mb-4
  grid
  size-12
  place-items-center
  rounded-2xl
`

const Lead = tiwi.strong`
  font-semibold
  text-primary
`

const Closing = tiwi(Inner)`
  text-center
`

const Links = tiwi.div`
  flex
  flex-wrap
  items-center
  justify-center
  gap-x-8
  gap-y-3
`

const Action = tiwi(Link)`
  inline-flex
  min-h-12
  items-center
  justify-center
  gap-2
  rounded-full
  text-base
  font-semibold
  text-primary
  underline-offset-4
  hover:underline
  focus-visible:outline-2
  focus-visible:outline-offset-4
  ${{
    primary: `
      bg-accent
      px-6
      audience-bright
      hover:bg-[#ffc328]
      hover:no-underline
    `,
  }}
`

const Explore = tiwi.nav`
  mx-auto
  mt-12
  flex
  max-w-xl
  flex-wrap
  items-center
  justify-center
  gap-x-8
  border-t
  border-line-1
  pt-5
`

const StoryLink = tiwi(Link)`
  inline-flex
  min-h-11
  items-center
  gap-1
  rounded-sm
  text-sm
  font-medium
  text-secondary
  hover:text-primary
  focus-visible:outline-2
`

//
// Component.
//

export const AudiencePage: FC<AudiencePageProps> = props => {
  const { audience, hero, heading, details, children } = props
  const { t, localize } = useLocale()

  return (
    <Page data-audience={audience}>
      {hero}
      <Inner>
        <Title>{t(heading)}</Title>
        <Features>{children}</Features>
      </Inner>

      <More>
        <Inner>
          <Title>{t('audience.more')}</Title>
          <Details>
            {details.map(detail => (
              <Detail key={detail.title}>
                <IconTile><AudienceIcon name={detail.icon} /></IconTile>
                <Lead>{t(detail.title)}</Lead>{' '}{t(detail.body)}
              </Detail>
            ))}
          </Details>
        </Inner>
      </More>

      <Closing>
        <Title>{t('audience.next')}</Title>
        <Links>
          <Action to={localize('/guide')} $primary>{t('home.cta.guide')}</Action>
          <Action to={localize('/rfds')}>
            {t('audience.decisions')} <AudienceIcon name="arrow" size={18} />
          </Action>
        </Links>
        <Explore aria-label={t('audience.explore', { brand: BRAND.name })}>
          {Object.values(AUDIENCES).filter(link => link !== AUDIENCES[audience]).map(link => (
            <StoryLink key={link.href} to={localize(link.href)}>
              {t(link.labelKey)} <AudienceIcon name="arrow" size={15} />
            </StoryLink>
          ))}
        </Explore>
      </Closing>
    </Page>
  )
}
