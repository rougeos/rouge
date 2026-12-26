import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { useTranslations } from '../i18n'
import { RFD_CATEGORIES, RFD_COUNTS } from '../lib/rfds'
import { RfdPlate } from './rfdPlate'

//
// Props.
//

//
// Style.
//

const Masthead = tiwi.header`
  rfd-grid
  overflow-hidden
`

const Layout = tiwi.div`
  rfd-frame
  grid
  items-center
  pt-10
  md:grid-cols-[58%_42%]
  md:py-16
  lg:py-20
`

const Kicker = tiwi.p`
  rfd-label
  flex
  items-center
  gap-3
`

const Book = tiwi.svg`
  size-6
  shrink-0
`

const Title = tiwi.h1`
  mt-5
  font-semibold
  text-[clamp(40px,5.5vw,68px)]
  leading-[1.04]
  tracking-[-0.06em]
  text-balance
`

const Introduction = tiwi.p`
  rfd-muted
  mt-5
  max-w-[49ch]
  text-balance
  text-base
  leading-[1.65]
  lg:text-lg
  lg:leading-[1.65]
`

const Figures = tiwi.dl`
  mt-7
  flex
  w-fit
  max-w-full
  flex-wrap
  gap-y-2
  border-t
  border-line-1
  pt-4
  font-mono
  tabular-nums
  md:mt-9
`

const Figure = tiwi.div`
  flex
  flex-col-reverse
  gap-1.5
  px-5
  border-e
  border-line-2
  first:ps-0
  last:pe-0
  last:border-e-0
  sm:px-7
  lg:flex-row-reverse
  lg:items-baseline
  lg:gap-2.5
`

const Label = tiwi.dt`
  rfd-muted
  text-code-xs
`

const Count = tiwi.dd`
  text-lg
  tracking-tight
  font-medium
`

const Artwork = tiwi.div`
  relative
  mt-10
  mb-6
  md:-me-3
  xl:-me-8
  md:-my-12
`

//
// Component.
//

export const RfdMasthead: FC = () => {
  const t = useTranslations()

  return (
    <Masthead>
      <Layout>
        <div>
          <Kicker>
            <Book viewBox="0 0 24 24" stroke="currentColor" fill="none" strokeWidth="1.6" strokeLinejoin="round" aria-hidden="true">
              <path d="M12 6C9 4 6 3 2 4v15c4-1 7 0 10 2 3-2 6-3 10-2V4c-4-1-7 0-10 2Zm0 0v15" />
              <path d="M15 5v9l2-2.5 2 1.5V4" stroke="var(--color-accent)" fill="var(--color-accent)" />
            </Book>
            {t('rfds.eyebrow')}
          </Kicker>
          <Title>{t('rfds.title')}</Title>
          <Introduction>{t('rfds.description', { brand: BRAND.name })}</Introduction>
          <Figures>
            <Figure>
              <Label>{t('rfds.stats.total')}</Label>
              <Count>{RFD_COUNTS.total}</Count>
            </Figure>
            <Figure>
              <Label>{t('rfds.featured.title')}</Label>
              <Count>{String(RFD_COUNTS.featured).padStart(2, '0')}</Count>
            </Figure>
            <Figure>
              <Label>{t('rfds.stats.areas')}</Label>
              <Count>{String(RFD_CATEGORIES.length).padStart(2, '0')}</Count>
            </Figure>
          </Figures>
        </div>
        <Artwork>
          <RfdPlate />
        </Artwork>
      </Layout>
    </Masthead>
  )
}
