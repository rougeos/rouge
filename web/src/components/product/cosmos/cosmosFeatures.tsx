import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import { TabIcon } from './tabIcon'
import { WindowStudy } from './windowStudy'

//
// Style.
//

const Band = tiwi.section`
  product-width
  py-16
  sm:py-24
  lg:py-32
`

const Title = tiwi.h2`
  product-display
  mb-8
  sm:mb-12
`

const Grid = tiwi.div`
  grid
  gap-x-6
  gap-y-12
  md:grid-cols-12
  md:gap-y-18
`

const Feature = tiwi.figure`
  min-w-0
  md:col-span-5
  ${{
    wide: `md:col-span-7`,
  }}
`

const Stage = tiwi.div`
  product-stage
  grid
  h-[clamp(300px,58vw,460px)]
  place-items-center
  md:h-[clamp(340px,37vw,460px)]
  ${{
    scene: {
      command: `
        cosmos-mountain
        bg-center
        bg-cover
      `,
      split: `cosmos-aurora`,
      vault: `
        bg-[radial-gradient(ellipse_at_top,#eaffff,#9be8da_48%,#389eac)]
      `,
      gpu: `
        bg-[#070721]
      `,
    },
  }}
`

const Palette = tiwi.div`
  w-[86%]
  rounded-[1.2em]
  bg-surface-1/90
  p-[0.55em]
  text-[clamp(13px,3.2cqw,21px)]
  font-medium
  shadow-floating
  backdrop-blur-xl
`

const Query = tiwi.div`
  mb-[0.4em]
  flex
  items-center
  gap-[0.6em]
  p-[0.65em]
  text-[1.25em]
  [&_svg]:size-[1em]
`

const Cursor = tiwi.span`
  border-e-2
  border-accent
  pe-0.5
`

const Key = tiwi.kbd`
  ms-auto
  rounded-md
  bg-surface-1
  px-[0.55em]
  py-[0.28em]
  font-sans
  text-[0.72em]
  shadow-material-control
`

const Choice = tiwi.div`
  flex
  items-center
  gap-[0.75em]
  rounded-[0.65em]
  px-[0.85em]
  py-[0.7em]
  ${{
    selected: `
      bg-accent
      text-on-accent
    `,
  }}
`

const Hint = tiwi.span`
  ms-auto
  text-[0.78em]
  opacity-80
  [@container(width<420px)]:hidden
`

const Desk = tiwi.div`
  absolute
  start-[5%]
  top-[9%]
  h-full
  w-[90%]
  text-[1cqw]
`

const Profiles = tiwi.div`
  flex
  w-[86%]
  flex-col
  items-center
  gap-[3cqw]
  text-[clamp(13px,4cqw,19px)]
  font-medium
`

const Lock = tiwi.div`
  mb-[1cqw]
  grid
  size-[20cqw]
  place-items-center
  rounded-[32%]
  bg-linear-to-br
  from-[#6aebd8]
  via-[#168f93]
  to-[#11496f]
  text-white
  shadow-[inset_0_2px_2px_#ffffff99,0_3cqw_5cqw_-1cqw_#0b4f6177]
  [&_svg]:size-1/2
`

const Account = tiwi.div`
  flex
  w-full
  items-center
  gap-[3cqw]
  rounded-[1em]
  bg-surface-1/90
  p-[0.85em]
  shadow-[0_2cqw_4cqw_-1cqw_#09475066]
  [&:nth-child(2)]:-translate-x-[4%]
  last:translate-x-[4%]
`

const Avatar = tiwi.span`
  grid
  size-[2.5em]
  place-items-center
  rounded-full
  bg-[#355cde]
  text-white
  ${{
    personal: `bg-[#e15929]`,
  }}
`

const Email = tiwi.p`
  text-[0.8em]
  text-secondary
`

const Media = tiwi.div`
  cosmos-prism
  absolute
  inset-0
  bg-cover
  bg-center
`

const Lens = tiwi.div`
  cosmos-prism
  absolute
  top-[13%]
  end-[10%]
  size-[45cqw]
  rounded-full
  bg-size-[310%]
  bg-position-[66%_45%]
  shadow-[inset_0_2px_4px_#ffffffcc,inset_0_-8px_18px_#22227288,0_10px_40px_#020619aa]
`

const Caption = tiwi.figcaption`
  mt-5
  max-w-[34rem]
  px-2
  text-[clamp(16px,1.55vw,19px)]
  leading-[1.42]
  font-medium
  tracking-[-0.015em]
  text-secondary-solid
  sm:mt-6
  sm:px-3
`

const Lead = tiwi.strong`
  font-semibold
  text-primary
`

//
// Component.
//

export const CosmosFeatures: FC = () => {
  const t = useTranslations()

  return (
    <Band id="features">
      <Title>{t('cosmos.features')}</Title>
      <Grid>
        {(['command', 'split', 'vault', 'gpu'] as const).map(scene => (
          <Feature key={scene} $wide={scene === 'command' || scene === 'gpu'}>
            <Stage $scene={scene} aria-hidden="true">
              {scene === 'command' && (
                <Palette>
                  <Query>
                    <ProductGlyph name="search" />
                    <Cursor>{t('cosmos.command.query')}</Cursor>
                    <Key>{t('cosmos.commandKey')}</Key>
                  </Query>
                  <Choice $selected>
                    <TabIcon page="mountain" />
                    {t('cosmos.mountain')}
                    <Hint>{t('cosmos.command.switch')}</Hint>
                    <ProductGlyph name="next" />
                  </Choice>
                  <Choice>
                    <ProductGlyph name="search" />
                    {t('cosmos.command.find')}
                  </Choice>
                  <Choice>
                    <ProductGlyph name="plus" />
                    {t('cosmos.command.new')}
                  </Choice>
                </Palette>
              )}
              {scene === 'split' && (
                <Desk><WindowStudy page="mountain" layout="split" /></Desk>
              )}
              {scene === 'vault' && (
                <Profiles>
                  <Lock><ProductGlyph name="lock" /></Lock>
                  {(['work', 'personal'] as const).map(space => (
                    <Account key={space}>
                      <Avatar $personal={space === 'personal'}><ProductGlyph name={space} /></Avatar>
                      <div>
                        {t(`cosmos.${space}`)}
                        <Email>{t(space === 'work' ? 'cosmos.vault.work' : 'cosmos.vault.home')}</Email>
                      </div>
                    </Account>
                  ))}
                </Profiles>
              )}
              {scene === 'gpu' && (
                <>
                  <Media />
                  <Lens />
                </>
              )}
            </Stage>
            <Caption>
              <Lead>{t(`cosmos.${scene}.title`)}</Lead>{' '}
              {t(`cosmos.${scene}.body`)}
            </Caption>
          </Feature>
        ))}
      </Grid>
    </Band>
  )
}
