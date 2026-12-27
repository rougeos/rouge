import type { FC } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useLocale } from '../../i18n'
import { HomeIcon } from './homeIcon'
import { HomeSection } from './homeSection'

//
// Constants.
//

const DETAILS = ['sleep', 'display', 'language', 'apps', 'private', 'open'] as const

//
// Props.
//

interface HomeDetailsProps {
  readonly title: string
}

//
// Style.
//

const Grid = tiwi.ul`
  grid
  gap-x-10
  gap-y-10
  sm:grid-cols-2
  lg:grid-cols-3
  lg:gap-x-14
  lg:gap-y-16
`

const Icon = tiwi.div`
  mb-4
  text-[48px]
  sm:mb-5
`

const Detail = tiwi.p`
  text-[17px]
  leading-[1.45]
  text-pretty
  text-secondary
`

const Lead = tiwi.strong`
  font-semibold
  text-primary
`

const Decisions = tiwi(Link)`
  rounded
  font-semibold
  text-primary
  underline
  decoration-accent
  decoration-2
  underline-offset-4
  hover:decoration-current
  focus-visible:ring-2
  focus-visible:ring-focus-ring
`

//
// Component.
//

export const HomeDetails: FC<HomeDetailsProps> = props => {
  const { title } = props
  const { t, localize } = useLocale()

  return (
    <HomeSection title={title} isTinted>
      <Grid>
        {DETAILS.map(item => (
          <li key={item}>
            <Icon><HomeIcon name={item} isTile /></Icon>
            <Detail>
              {item === 'open' ? (
                <Decisions to={localize('/rfds')}>{t('home.more.open.title')}</Decisions>
              ) : (
                <Lead>{t(`home.more.${item}.title`)}</Lead>
              )}{' '}
              {t(`home.more.${item}.story`, { browser: BRAND.browserName })}
            </Detail>
          </li>
        ))}
      </Grid>
    </HomeSection>
  )
}
