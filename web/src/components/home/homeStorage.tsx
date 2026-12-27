import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { HomeIcon } from './homeIcon'
import { HomeSection } from './homeSection'

//
// Props.
//

interface HomeStorageProps {
  readonly title: string
}

//
// Style.
//

const Spread = tiwi.div`
  grid
  gap-x-5
  gap-y-12
  md:grid-cols-[1.45fr_1fr]
  lg:gap-y-16
`

const Figure = tiwi.figure`
  min-w-0

  ${{
    wide: `md:col-span-full`,
  }}
`

const Stage = tiwi.div`
  relative
  flex
  h-[clamp(248px,30vw,398px)]
  items-center
  justify-center
  gap-[4%]
  overflow-hidden
  rounded-[28px]
  text-primary

  ${{
    art: {
      folders: `
        [background:radial-gradient(ellipse_at_45%_88%,light-dark(#ffdf97,#784a18),light-dark(#fff7e6,#311f16)_88%)]
      `,
      backup: `
        [background:linear-gradient(135deg,#cbcafa,#8d87e5_50%,#4a4497)]
      `,
      update: `
        h-[clamp(230px,24vw,330px)]
        gap-[6%]
        [background:radial-gradient(ellipse_at_50%_20%,light-dark(#f3fcff,#233946),light-dark(#ceebef,#142127))]
      `,
    },
  }}
`

const Folder = tiwi.div`
  flex
  w-[24%]
  flex-col
  items-center
  gap-3
  font-mono
  text-[clamp(13px,1.4vw,18px)]
  font-medium
  before:aspect-[20/17]
  before:w-full
  before:bg-[url(/home/folder.svg)]
  before:bg-contain
  before:drop-shadow-[0_10px_9px_#9a390331]
`

const Drive = tiwi.div`
  size-full
  bg-[url(/home/drive.svg)]
  bg-top
  bg-no-repeat
  [background-size:auto_100%]
  drop-shadow-[0_24px_13px_#1c114c77]
`

const Version = tiwi.div`
  flex
  w-[30%]
  max-w-60
  flex-col
  items-center
  gap-5
  text-center
  text-[clamp(13px,1.4vw,18px)]
  font-medium
  leading-tight
  text-balance
`

const Label = tiwi.span`
  min-h-[2.5em]
  sm:min-h-0
`

const System = tiwi.div`
  relative
  grid
  aspect-[1.45]
  w-full
  place-items-center
  rounded-[18%/26%]
  bg-[url(/home/dunes.svg)]
  bg-cover
  bg-center
  shadow-[0_2px_0_#e0e4e4,0_5px_0_#99a7ac,0_7px_0_#dae4eb,0_9px_0_#829399,0_22px_20px_-6px_#03202e4d]
  after:absolute
  after:inset-0
  after:rounded-[inherit]
  after:shadow-[inset_0_1px_2px_#fff9]

  ${{
    fallback: `bg-[url(/home/lake.svg)]`,
  }}
`

const Check = tiwi.span`
  absolute
  -end-2
  -bottom-2
  grid
  size-[1.65em]
  place-items-center
  rounded-full
  bg-surface-1
  text-[clamp(18px,2.5vw,32px)]
  shadow-md
  [&_svg]:stroke-positive
`

const Return = tiwi.svg`
  mb-12
  w-[14%]
  max-w-28
  fill-none
  stroke-current
  rtl:-scale-x-100
`

const Caption = tiwi.figcaption`
  mx-2
  mt-5
  max-w-[800px]
  text-[17px]
  leading-[1.45]
  text-pretty
  text-secondary
  sm:mx-4
  sm:mt-6
  sm:text-lg
`

const Lead = tiwi.strong`
  font-semibold
  text-primary
`

//
// Component.
//

export const HomeStorage: FC<HomeStorageProps> = props => {
  const { title } = props
  const t = useTranslations()

  return (
    <HomeSection title={title}>
      <Spread>
        <Figure>
          <Stage $art="folders">
            <Folder dir="ltr">{t('home.storage.user')}</Folder>
            <Folder dir="ltr">{t('home.storage.apps')}</Folder>
            <Folder dir="ltr">{t('home.storage.config')}</Folder>
          </Stage>
          <Caption>
            <Lead>{t('home.storage.folders.title')}</Lead>{' '}{t('home.storage.folders.story')}
          </Caption>
        </Figure>

        <Figure>
          <Stage $art="backup" aria-hidden="true"><Drive /></Stage>
          <Caption>
            <Lead>{t('home.storage.backup.title')}</Lead>{' '}{t('home.storage.backup.story')}
          </Caption>
        </Figure>

        <Figure $wide>
          <Stage $art="update">
            <Version><System /><Label>{t('home.storage.new')}</Label></Version>
            <Return aria-hidden="true" viewBox="0 0 100 64" strokeWidth={4} strokeLinecap="round" strokeLinejoin="round">
              <path d="M5 50Q50 -17 95 50M72 48L95 50L94 27" />
            </Return>
            <Version>
              <System $fallback><Check><HomeIcon name="check" /></Check></System>
              <Label>{t('home.storage.previous')}</Label>
            </Version>
          </Stage>
          <Caption>
            <Lead>{t('home.storage.update.title')}</Lead>{' '}{t('home.storage.update.story')}
          </Caption>
        </Figure>
      </Spread>
    </HomeSection>
  )
}
