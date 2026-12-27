import type { FC } from 'react'
import { createFileRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { AppleHero } from '../../components/audience/appleHero'
import { AudienceFeature } from '../../components/audience/audienceFeature'
import { AudienceIcon } from '../../components/audience/audienceIcon'
import { AudiencePage } from '../../components/audience/audiencePage'
import { DesktopWindow } from '../../components/audience/desktopWindow'
import { useTranslations } from '../../i18n'
import { audienceHead } from '../../lib/audienceHead'

//
// Constants.
//

const DETAILS = [
  { icon: 'globe', title: 'apple.languages', body: 'apple.languages.body' },
  { icon: 'windows', title: 'apple.resume', body: 'apple.resume.body' },
  { icon: 'type', title: 'apple.type', body: 'apple.type.body' },
  { icon: 'code', title: 'audience.mit', body: 'audience.mit.body' },
  { icon: 'heart', title: 'apple.free', body: 'apple.free.body' },
  { icon: 'lock', title: 'apple.privacy', body: 'apple.privacy.body' },
] as const

//
// Style.
//

const MenuScene = tiwi.div`
  audience-wallpaper
  grid
  size-full
  content-between
  justify-items-center
  gap-8
  pb-5
  text-[clamp(14px,4.5cqw,22px)]
  tracking-[-0.02em]
`

const MenuBar = tiwi.div`
  flex
  w-full
  items-center
  justify-center
  gap-[5cqw]
  bg-material
  py-[0.5em]
  backdrop-material
`

const MenuAnchor = tiwi.div`
  relative
  rounded-lg
  bg-fill-2
  px-[0.65em]
  py-[0.25em]
`

const Menu = tiwi.div`
  absolute
  end-0
  top-full
  mt-[0.35em]
  w-[13em]
  rounded-2xl
  bg-material
  p-[0.4em]
  shadow-floating
  backdrop-material
`

const MenuRow = tiwi.div`
  flex
  items-center
  justify-between
  rounded-lg
  px-[0.65em]
  py-[0.3em]
  ${{
    selected: `
      bg-accent
      audience-bright
      text-primary
    `,
  }}
`

const Dock = tiwi.div`
  flex
  gap-[2.5cqw]
  rounded-[1.3em]
  bg-material
  p-[2cqw]
  shadow-lg
  backdrop-material
`

const App = tiwi.span`
  audience-tile
  grid
  size-[11cqw]
  place-items-center
  rounded-[28%]
  [&>svg]:size-[58%]
`

const Picture = tiwi.div`
  audience-picture
  grid
  size-full
  place-items-center
`

const CloseUp = tiwi.div`
  w-[91%]
  max-w-[535px]
`

const Backup = tiwi.div`
  audience-backup
  grid
  size-full
  place-items-center
`

const Drive = tiwi.div`
  audience-drive
  grid
  aspect-[1.25]
  w-[55%]
  max-w-[300px]
  place-items-center
  rounded-[15%/18%]
`

const Dial = tiwi.div`
  audience-dial
  grid
  aspect-square
  w-[48%]
  place-items-center
  rounded-full
  [&>svg]:size-[64%]
`

const Devices = tiwi.div`
  audience-devices
  relative
  grid
  size-full
  place-items-center
`

const Laptop = tiwi.div`
  audience-laptop
  relative
  me-[9%]
  aspect-[1.6]
  w-[65%]
  max-w-[370px]
  rounded-[4cqw]
`

const Display = tiwi.div`
  audience-wallpaper
  size-full
  rounded-[2.6cqw]
`

const Phone = tiwi.div`
  audience-phone
  absolute
  end-[-21%]
  bottom-[-10%]
  aspect-[0.51]
  w-[31%]
  rounded-[4cqw]
`

//
// Component.
//

const AppleFans: FC = () => {
  const t = useTranslations()

  return (
    <AudiencePage audience="apple" hero={<AppleHero />} heading="apple.features" details={DETAILS}>
      <AudienceFeature
        title="apple.controls.title"
        body="apple.controls.body"
        links={[{ href: '/rfds/D63', label: 'apple.controls.link' }]}
      >
        <MenuScene aria-hidden="true">
          <MenuBar>
            <strong>{t('audience.preview')}</strong>
            {t('apple.menu.file')}
            <span>{t('apple.menu.edit')}</span>
            <MenuAnchor>
              {t('apple.menu.view')}
              <Menu>
                <MenuRow>{t('apple.menu.zoom')}<bdi>⌘+</bdi></MenuRow>
                <MenuRow>{t('apple.menu.out')}<bdi>⌘−</bdi></MenuRow>
                <MenuRow $selected>{t('apple.menu.actual')}<bdi>⌘1</bdi></MenuRow>
              </Menu>
            </MenuAnchor>
          </MenuBar>
          <Dock>
            <App><AudienceIcon name="folder" /></App>
            <App><AudienceIcon name="photo" /></App>
            <App><AudienceIcon name="globe" /></App>
            <App><AudienceIcon name="book" /></App>
          </Dock>
        </MenuScene>
      </AudienceFeature>

      <AudienceFeature
        title="apple.preview.title"
        body="apple.preview.body"
        isWide
        links={[{ href: '/rfds/D168', label: 'apple.preview.link' }]}
      >
        <Picture>
          <CloseUp><DesktopWindow shot="preview" /></CloseUp>
        </Picture>
      </AudienceFeature>

      <AudienceFeature
        title="apple.backup.title"
        body="apple.backup.body"
        isWide
        links={[
          { href: '/rfds/D100', label: 'apple.backup.link' },
          { href: '/rfds/D116', label: 'apple.format.link' },
        ]}
      >
        <Backup aria-hidden="true">
          <Drive><Dial><AudienceIcon name="history" /></Dial></Drive>
        </Backup>
      </AudienceFeature>

      <AudienceFeature
        title="apple.devices.title"
        body="apple.devices.body"
        links={[{ href: '/rfds/D69', label: 'apple.devices.link' }]}
      >
        <Devices aria-hidden="true">
          <Laptop>
            <Display />
            <Phone><Display /></Phone>
          </Laptop>
        </Devices>
      </AudienceFeature>
    </AudiencePage>
  )
}

export const Route = createFileRoute('/for/apple-fans')({
  head: ({ match }) => audienceHead('apple', 'apple.lead', match.pathname),
  component: AppleFans,
})
