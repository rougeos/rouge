import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import { CosmosSection } from './cosmosSection'
import { PAGES, PROFILES } from './previewData'
import { SiteIcon } from './siteIcon'

//
// Style.
//

const Pair = tiwi.div`
  grid
  gap-x-6
  gap-y-10
  md:grid-cols-2
`

const Scene = tiwi.div`
  product-stage
  aspect-[1.38]
  ${{
    artwork: {
      layouts: `[background:radial-gradient(ellipse_at_10%_0%,#caf4ff,transparent_72%),linear-gradient(145deg,#87c7ff,#6272fc_80%,#4441f8)]`,
      profiles: `cosmos-prism bg-cover bg-center`,
    },
  }}
`

const Comparison = tiwi.div`
  grid
  h-full
  grid-cols-2
  gap-[3cqw]
  p-[6cqw]
`

const Sample = tiwi.div`
  cosmos-window
  relative
  flex
  min-h-0
  flex-col
  gap-[1cqw]
  rounded-[1.8cqw]
  p-[1cqw]
  text-[1.6cqw]
`

const Bar = tiwi.div`
  flex
  h-[3.8cqw]
  items-center
  gap-[1cqw]
  px-[0.8cqw]
  [&_svg]:size-[2cqw]
`

const Url = tiwi.div`
  mx-auto
  w-[72%]
  truncate
  rounded-[0.8cqw]
  bg-material-control
  text-center
  leading-[3.2cqw]
  shadow-xs
`

const Body = tiwi.div`
  flex
  min-h-0
  flex-1
  gap-[1cqw]
  ${{
    top: `flex-col`,
  }}
`

const Tabs = tiwi.div`
  flex
  w-[9cqw]
  flex-col
  gap-[0.7cqw]
  ${{
    top: `w-full flex-row`,
  }}
`

const Item = tiwi.span`
  flex
  items-center
  gap-[0.5cqw]
  rounded-[0.7cqw]
  p-[0.4cqw]
  first:bg-material-segment
  first:shadow-xs
  before:size-[1.7cqw]
  before:shrink-0
  before:rounded-[30%]
  first:before:bg-orange-500
  nth-2:before:bg-red-500
  last:before:bg-emerald-500
`

const Picture = tiwi.div`
  cosmos-mountain
  grid
  flex-1
  place-content-center
  rounded-[1cqw]
  bg-cover
  bg-center
  font-serif
  text-[4cqw]
  tracking-[-0.06em]
  product-on-photo
  text-primary
`

const Search = tiwi.div`
  absolute
  start-[12.5cqw]
  end-[2.5cqw]
  top-[7.2cqw]
  flex
  items-center
  gap-[1cqw]
  rounded-[1.2cqw]
  bg-surface-1/95
  p-[1cqw]
  text-[1.7cqw]
  leading-[2.4cqw]
  font-medium
  whitespace-nowrap
  shadow-lg
  [&_svg]:size-[2cqw]
  ${{
    top: `start-[7.5cqw] end-[7.5cqw] top-[10.9cqw]`,
  }}
`

const Panes = tiwi.div`
  flex
  h-full
  items-center
  justify-center
`

const Profile = tiwi.div`
  cosmos-window
  w-[43cqw]
  rounded-[3.5cqw]
  p-[2cqw]
  text-[2.6cqw]
  font-medium
  first:-me-[4cqw]
  first:-translate-y-[4cqw]
  first:-rotate-6
  last:translate-y-[4cqw]
  last:rotate-6
`

const ProfileName = tiwi.div`
  mb-[2cqw]
  flex
  items-center
  gap-[1.6cqw]
  border-b
  border-line-1
  p-[1.5cqw]
  pb-[3cqw]
  text-[3cqw]
  font-semibold
  [&_svg]:size-[3.6cqw]
`

const Row = tiwi.div`
  flex
  items-center
  gap-[1.4cqw]
  rounded-[1.5cqw]
  p-[1.6cqw]
  nth-2:bg-material-segment
  nth-2:shadow-sm
  [&>span]:size-[3.7cqw]!
  [&_svg]:size-[2.8cqw]!
`

const Caption = tiwi.figcaption`
  mx-2
  mt-5
  max-w-[47ch]
  text-[clamp(16px,1.4vw,19px)]
  leading-[1.45]
  font-medium
  tracking-[-0.015em]
  text-pretty
  text-secondary
  sm:mx-4
`

const Lead = tiwi.strong`
  font-semibold
  text-primary
`

//
// Component.
//

export const CosmosLayout: FC = () => {
  const t = useTranslations()
  return (
    <CosmosSection id="layout" title={t('cosmos.layoutTitle')} introduction={t('cosmos.layoutIntro')}>
      <Pair>
        <figure>
          <Scene $artwork="layouts">
            <Comparison>
              {(['left', 'top'] as const).flatMap(position =>
                (['bar', 'palette'] as const).map(control => (
                  <Sample
                    key={position + control}
                    role="img"
                    aria-label={t('cosmos.compare', {
                      position: t(`cosmos.${position}`),
                      control: t(`cosmos.${control}`),
                    })}
                  >
                    <Bar>
                      <ProductGlyph name="back" />
                      <ProductGlyph name="next" />
                      {control === 'bar' && <Url>{PAGES.journal.url}</Url>}
                    </Bar>
                    <Body $top={position === 'top'}>
                      <Tabs $top={position === 'top'}>
                        {PROFILES.personal.slice(0, 3).map(site => (
                          <Item key={site}>{t(`cosmos.${site}`)}</Item>
                        ))}
                      </Tabs>
                      <Picture>{t('cosmos.traverse')}</Picture>
                    </Body>
                    {control === 'palette' && (
                      <Search $top={position === 'top'}>
                        <ProductGlyph name="search" />
                        {t('cosmos.find')}
                      </Search>
                    )}
                  </Sample>
                )),
              )}
            </Comparison>
          </Scene>
          <Caption><Lead>{t('cosmos.mix')}</Lead> {t('cosmos.mixText')}</Caption>
        </figure>
        <figure>
          <Scene $artwork="profiles">
            <Panes aria-hidden="true">
              {(['personal', 'studio'] as const).map(profile => (
                <Profile key={profile}>
                  <ProfileName>
                    <ProductGlyph name={profile === 'personal' ? 'personal' : 'work'} />
                    {t(`cosmos.${profile}`)}
                  </ProfileName>
                  {PROFILES[profile].map(site => (
                    <Row key={site}>
                      <SiteIcon site={site} />
                      {t(`cosmos.${PAGES[site].title}`)}
                    </Row>
                  ))}
                </Profile>
              ))}
            </Panes>
          </Scene>
          <Caption><Lead>{t('cosmos.swipe')}</Lead> {t('cosmos.swipeText')}</Caption>
        </figure>
      </Pair>
    </CosmosSection>
  )
}
