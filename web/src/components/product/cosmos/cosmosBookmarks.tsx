import { useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import { CosmosSection } from './cosmosSection'
import { PAGES } from './previewData'
import { PreviewPage } from './previewPage'
import { SiteIcon } from './siteIcon'

//
// Constants.
//

const STEPS = ['save', 'follow', 'resume'] as const

//
// Style.
//

const Scene = tiwi.div`
  product-stage
  [background:radial-gradient(ellipse_at_0%_90%,#ffbd83,transparent_60%),linear-gradient(130deg,#ffe0c7,#fa9c8d_48%,#bd6887)]
`

const Desktop = tiwi.div`
  mx-auto
  flex
  max-w-[1010px]
  flex-col
  justify-center
  gap-5
  p-[5cqw]
  @min-[760px]:flex-row
  @min-[760px]:items-center
  @min-[760px]:gap-[4cqw]
  @min-[760px]:px-7
`

const Window = tiwi.div`
  cosmos-window
  relative
  flex
  min-w-0
  flex-1
  flex-col
  rounded-window
  p-2
  text-xs
`

const Location = tiwi.div`
  mb-2
  flex
  items-center
  gap-2
  px-2
  pt-1
  pb-1
  text-xs
  @max-[480px]:text-[11px]
  [&>svg:last-child]:fill-amber-400
  [&>svg:last-child]:stroke-amber-500
`

const Url = tiwi.span`
  flex
  min-w-0
  flex-1
  items-center
  justify-center
  gap-2
  rounded-md
  bg-material-control
  px-2
  py-1.5
  shadow-xs
`

const Address = tiwi.span`
  truncate
`

const Canvas = tiwi.div`
  flex
  h-[clamp(228px,38cqw,366px)]
  gap-2
`

const Rail = tiwi.div`
  flex
  w-[clamp(110px,15cqw,160px)]
  flex-col
  gap-1
  px-1
  text-[clamp(11px,1.3cqw,14px)]
  font-medium
  @max-[540px]:hidden
`

const Group = tiwi.p`
  mt-2
  ps-2
  text-xs
  font-semibold
  text-secondary
`

const Tab = tiwi.div`
  flex
  items-center
  gap-2
  rounded-lg
  px-2
  py-2
  ${{
    selected: `bg-material-segment shadow-sm`,
  }}
`

const Favorite = tiwi(Button)`
  flex
  items-center
  gap-2
  rounded-lg
  bg-accent-tint
  p-2
  enabled:hover:bg-fill-3
  disabled:cursor-default
`

const Steps = tiwi.div`
  flex
  flex-col
  gap-1
  product-on-paper
  text-primary
  @min-[760px]:w-[26%]
  @min-[760px]:gap-2
`

const Step = tiwi(Button)`
  flex
  min-h-11
  items-center
  gap-3
  rounded-full
  px-3
  py-2
  text-start
  text-[clamp(15px,1.68cqw,19px)]
  font-semibold
  tracking-[-0.02em]
  hover:bg-white/25
  aria-pressed:bg-white/90
  aria-pressed:shadow-md
  @min-[760px]:min-h-14
`

const Number = tiwi.span`
  grid
  size-7
  shrink-0
  place-items-center
  rounded-full
  bg-[#171731]
  text-sm
  product-on-photo
  text-primary
`

const Description = tiwi.p`
  mt-1
  px-3
  text-[clamp(14px,1.5cqw,17px)]
  font-medium
  leading-snug
  text-pretty
  min-h-[2.75em]
  @min-[760px]:min-h-[7em]
  @min-[760px]:pt-3
`

const Reset = tiwi(Button)`
  absolute
  end-4
  bottom-4
  inline-flex
  h-9
  items-center
  gap-2
  rounded-full
  bg-surface-1
  px-3
  text-xs
  font-medium
  shadow-lg
  hover:bg-surface-3
`

const Note = tiwi.p`
  mx-auto
  mt-6
  max-w-[700px]
  text-center
  text-base
  leading-snug
  font-medium
  text-balance
  text-secondary
  sm:text-lg
  sm:leading-snug
`

//
// Component.
//

export const CosmosBookmarks: FC = () => {
  const t = useTranslations()
  const [step, setStep] = useState<(typeof STEPS)[number]>('save')
  const page = step === 'save' ? 'journal' : step === 'follow' ? 'mail' : 'huts'

  return (
    <CosmosSection id="bookmarks" title={t('cosmos.bookTitle')} introduction={t('cosmos.bookIntro')} isTinted>
      <Scene>
        <Desktop>
          <Steps role="group" aria-label={t('cosmos.steps')}>
            {STEPS.map((item, index) => (
              <Step key={item} aria-pressed={item === step} onClick={() => setStep(item)}>
                <Number>{index + 1}</Number>
                {t(`cosmos.${item}`)}
              </Step>
            ))}
            <Description aria-live="polite">{t(`cosmos.${step}Text`)}</Description>
          </Steps>
          <Window data-step={step}>
            <Location>
              <ProductGlyph name="sidebar" />
              <Url>
                <ProductGlyph name="lock" size={13} />
                <Address dir="ltr">{PAGES[page].url}</Address>
              </Url>
              <ProductGlyph name="star" size={17} />
            </Location>
            <Canvas>
              <Rail>
                <Group>{t('cosmos.favorites')}</Group>
                <Favorite disabled={page !== 'mail'} onClick={() => setStep('resume')}>
                  <SiteIcon site="journal" />
                  {t('cosmos.traverse')}
                </Favorite>
                <Group>{t('cosmos.pinned')}</Group>
                <Tab><SiteIcon site="train" /> {t('cosmos.train')}</Tab>
                <Group>{t('cosmos.tabs')}</Group>
                <Tab $selected={page !== 'mail'}>
                  <SiteIcon site="journal" />
                  {t(step === 'save' ? 'cosmos.journal' : 'cosmos.huts')}
                </Tab>
                <Tab $selected={page === 'mail'}>
                  <SiteIcon site="mail" /> {t('cosmos.mailTab')}
                </Tab>
              </Rail>
              <PreviewPage page={page} />
            </Canvas>
            {step === 'resume' && (
              <Reset onClick={() => setStep('save')}>
                <ProductGlyph name="personal" size={15} />
                {t('cosmos.return')}
              </Reset>
            )}
          </Window>
        </Desktop>
      </Scene>
      <Note>{t('cosmos.pins')}</Note>
    </CosmosSection>
  )
}
