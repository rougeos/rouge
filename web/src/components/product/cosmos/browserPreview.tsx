import { Fragment, useRef, useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import { PAGES, PROFILES, type Page, type Profile, type Site } from './previewData'
import { PreviewControls } from './previewControls'
import { PreviewPage } from './previewPage'
import { SiteIcon } from './siteIcon'

//
// Types.
//

interface Session {
  readonly tab: Site
  readonly isReading: boolean
  readonly canGoForward: boolean
}

//
// Style.
//

const Stage = tiwi.figure`
  relative
  mx-auto
  mt-10
  w-[94%]
  max-w-[1060px]
  [container-type:inline-size]
  sm:mt-14
  sm:w-[88%]
`

const Frame = tiwi.div`
  cosmos-orbit
  cosmos-window
  relative
  flex
  h-[clamp(342px,58cqw,615px)]
  flex-col
  rounded-window
  p-1.5
  text-start
  text-xs
  @min-[660px]:p-2
`

const Toolbar = tiwi.div`
  grid
  h-[42px]
  shrink-0
  grid-cols-[auto_minmax(0,1fr)_auto]
  items-center
  gap-1
  px-1
  pb-1
  @min-[660px]:h-[50px]
  @min-[660px]:grid-cols-[1fr_53%_1fr]
  @min-[660px]:gap-3
  @min-[660px]:px-2
  @min-[660px]:pb-2
`

const Tools = tiwi.div`
  flex
  items-center
  gap-0.5
  @min-[660px]:gap-1
`

const Lights = tiwi.span`
  cosmos-lights
  me-3
  hidden
  @min-[500px]:block
`

const Tool = tiwi(Button)`
  grid
  size-7
  shrink-0
  place-items-center
  rounded-md
  hover:bg-fill-2
  disabled:text-disabled
  disabled:pointer-events-none
  @min-[660px]:size-8
`

const Address = tiwi(Button)`
  flex
  h-7
  min-w-0
  items-center
  justify-center
  gap-1.5
  rounded-lg
  bg-material-control
  px-2
  text-[11px]
  shadow-xs
  @min-[660px]:h-8
  @min-[660px]:gap-2
  @min-[660px]:text-xs
  ${{
    palette: `bg-transparent shadow-none hover:bg-fill-2`,
  }}
`

const Key = tiwi.kbd`
  ms-1
  hidden
  rounded-box
  bg-fill-2
  px-1.5
  font-sans
  text-[11px]
  text-secondary
  @min-[660px]:block
`

const Label = tiwi.span`
  truncate
`

const SwitchProfile = tiwi(Button)`
  ms-auto
  flex
  min-h-8
  items-center
  gap-2
  rounded-lg
  px-2
  font-medium
  hover:bg-fill-2
`

const CompactName = tiwi.span`
  truncate
  @min-[660px]:hidden
`

const ProfileName = tiwi.span`
  hidden
  truncate
  @min-[660px]:block
`

const Body = tiwi.div`
  relative
  flex
  min-h-0
  flex-1
  gap-1
  @min-[660px]:gap-2
  ${{
    top: `flex-col`,
  }}
`

const Strip = tiwi.div`
  flex
  min-h-0
  shrink-0
  touch-pan-y
  flex-col
  gap-1
  px-1
  select-none
  ${{
    layout: {
      left: `w-[clamp(84px,21cqw,222px)] @min-[660px]:px-1.5`,
      top: `flex-row items-center gap-1 pb-1`,
    },
  }}
`

const Group = tiwi.p`
  mt-2
  mb-0.5
  ps-1
  text-[10px]
  font-semibold
  text-secondary
  @min-[660px]:ps-2
  @min-[660px]:text-[12px]
`

const Favorites = tiwi.div`
  flex
  gap-1
  @min-[660px]:gap-1.5
  ${{
    top: `me-1 hidden border-e border-line-1 pe-3 @min-[660px]:flex`,
  }}
`

const Favorite = tiwi(Button)`
  flex
  min-w-0
  flex-1
  flex-col
  items-center
  justify-center
  gap-1
  rounded-md
  bg-fill-2
  py-1.5
  text-[11px]
  font-medium
  hover:bg-fill-3
  @min-[660px]:rounded-lg
  @min-[660px]:py-2
  ${{
    top: `size-8 flex-none`,
  }}
`

const Tab = tiwi(Button)`
  flex
  h-8
  min-w-0
  items-center
  gap-1
  rounded-lg
  px-1
  text-start
  text-[11px]
  font-medium
  hover:bg-fill-2
  aria-pressed:bg-material-segment
  aria-pressed:shadow-sm
  @min-[660px]:h-9
  @min-[660px]:text-[13px]
  @min-[660px]:gap-2.5
  @min-[660px]:px-2.5
  ${{
    top: `flex-1 justify-center`,
  }}
`

const Palette = tiwi.div`
  absolute
  inset-x-0
  top-[8%]
  z-10
  mx-auto
  w-[90%]
  max-w-[440px]
  overflow-hidden
  rounded-2xl
  bg-surface-1/95
  ring-1
  ring-window-rim
  p-2
  shadow-floating
  backdrop-blur-xl
`

const Query = tiwi.div`
  mb-1
  flex
  items-center
  gap-2
  rounded-lg
  border
  border-line-1
  px-2
  py-1
  focus-within:ring-2
  focus-within:ring-focus-ring
`

const Input = tiwi.input`
  min-w-0
  flex-1
  rounded-box
  p-1
  text-sm
  focus-visible:outline-none!
`

const Result = tiwi(Button)`
  flex
  h-9
  w-full
  items-center
  gap-3
  rounded-md
  px-2
  font-medium
  hover:bg-fill-2
  focus-visible:bg-accent-tint
`

const Underlay = tiwi.div`
  relative
  product-on-photo
  text-primary
  [--color-focus-ring:#abd8ff]
`

const Caption = tiwi.figcaption`
  mt-4
  text-xs
  leading-relaxed
  drop-shadow-[0_1px_3px_#050936aa]
  text-primary
  max-sm:[&_strong]:block
`

//
// Component.
//

export const BrowserPreview: FC = () => {
  const t = useTranslations()
  const [position, setPosition] = useState<'left' | 'top'>('left')
  const [address, setAddress] = useState<'bar' | 'palette'>('bar')
  const [profile, setProfile] = useState<Profile>('personal')
  const [sessions, setSessions] = useState<Record<Profile, Session>>({
    personal: { tab: 'journal', isReading: false, canGoForward: false },
    studio: { tab: 'prism', isReading: false, canGoForward: false },
  })
  const [isOpen, setIsOpen] = useState(false)
  const [query, setQuery] = useState('')
  const trigger = useRef<HTMLButtonElement>(null)
  const swipe = useRef({ x: 0, y: 0 })
  const wheel = useRef({ time: 0, distance: 0 })
  const session = sessions[profile]
  const sites = PROFILES[profile]
  const other = profile === 'personal' ? 'studio' : 'personal'
  const isTop = position === 'top'
  const isPrimary = session.tab === sites[0]
  const isPalette = address === 'palette'
  const pageFor = (site: Site): Page => {
    if (site === sites[0] && session.isReading) {
      return profile === 'personal' ? 'huts' : 'process'
    }
    return site
  }
  const page = pageFor(session.tab)
  const setSession = (next: Session) => {
    setSessions(previous => ({ ...previous, [profile]: next }))
  }
  const changeProfile = (next: Profile) => {
    setProfile(next)
    setIsOpen(false)
  }
  const openPalette = () => {
    setQuery('')
    setIsOpen(true)
  }
  const closePalette = () => {
    setIsOpen(false)
    trigger.current?.focus()
  }
  const selectTab = (tab: Site) => {
    setSession({ ...session, tab })
    if (isOpen) {
      closePalette()
    }
  }
  const navigate = (isReading: boolean) => {
    setIsOpen(false)
    setSession({ tab: sites[0], isReading, canGoForward: !isReading })
  }
  const swipeBy = (distance: number) => {
    changeProfile(distance > 0 ? 'studio' : 'personal')
  }
  const results = sites.filter(site => {
    const title = t(`cosmos.${PAGES[pageFor(site)].title}`)
    return [title, t(`cosmos.${site}`), PAGES[site].url].some(value =>
      value.toLocaleLowerCase().includes(query.toLocaleLowerCase().trim()),
    )
  })

  return (
    <Stage aria-label={t('cosmos.preview')}>
      <Frame
        data-page={page}
        data-position={position}
        data-address={address}
        data-profile={profile}
        onKeyDown={event => {
          if (event.key === 'Escape' && isOpen) {
            closePalette()
          }
        }}
        onBlur={event => {
          if (!event.currentTarget.contains(event.relatedTarget)) {
            setIsOpen(false)
          }
        }}
      >
        <Toolbar>
          <Tools>
            <Lights aria-hidden="true" />
            <Tool
              aria-label={t('cosmos.back')}
              title={t('cosmos.back')}
              disabled={!isPrimary || !session.isReading}
              onClick={() => navigate(false)}
            >
              <ProductGlyph name="back" size={16} />
            </Tool>
            <Tool
              aria-label={t('cosmos.forward')}
              title={t('cosmos.forward')}
              disabled={!isPrimary || !session.canGoForward}
              onClick={() => navigate(true)}
            >
              <ProductGlyph name="next" size={16} />
            </Tool>
          </Tools>
          <Address
            ref={trigger}
            aria-label={t('cosmos.open')}
            aria-expanded={isOpen}
            $palette={isPalette}
            onClick={isOpen ? closePalette : openPalette}
          >
            <ProductGlyph name={isPalette ? 'search' : 'lock'} size={14} />
            <Label dir="ltr">{isPalette ? PAGES[page].url.split('/')[0] : PAGES[page].url}</Label>
            <Key>⌘L</Key>
          </Address>
          <SwitchProfile
            aria-label={t('cosmos.switch', { profile: t(`cosmos.${other}`) })}
            onClick={() => changeProfile(other)}
          >
            <ProductGlyph name={profile === 'personal' ? 'personal' : 'work'} size={16} />
            <ProfileName>{t(`cosmos.${profile}`)}</ProfileName>
            <ProductGlyph name="down" size={13} />
          </SwitchProfile>
        </Toolbar>
        <Body $top={isTop}>
          <Strip
            $layout={position}
            onWheel={event => {
              if (isTop || Math.abs(event.deltaX) <= Math.abs(event.deltaY)) {
                return
              }
              const { time, distance } = wheel.current
              const delta = event.deltaX + (event.timeStamp - time > 160 ? 0 : distance)
              wheel.current = { time: event.timeStamp, distance: delta }
              if (Math.abs(delta) > 60) {
                swipeBy(delta)
              }
            }}
            onTouchStart={event => {
              const touch = event.touches[0]
              swipe.current = { x: touch.clientX, y: touch.clientY }
            }}
            onTouchEnd={event => {
              const touch = event.changedTouches[0]
              const dx = swipe.current.x - touch.clientX
              const dy = swipe.current.y - touch.clientY
              if (!isTop && Math.abs(dx) > Math.max(40, Math.abs(dy))) {
                swipeBy(dx)
              }
            }}
          >
            {!isTop && <Group>{t('cosmos.favorites')}</Group>}
            <Favorites $top={isTop}>
              {sites.slice(0, 3).map(site => (
                <Favorite
                  key={site}
                  $top={isTop}
                  title={t(`cosmos.${site}`)}
                  aria-label={t(`cosmos.${site}`)}
                  onClick={() => selectTab(site)}
                >
                  <SiteIcon site={site} size={isTop ? 17 : 20} />
                  {!isTop && <ProfileName>{t(`cosmos.${site}`)}</ProfileName>}
                </Favorite>
              ))}
            </Favorites>
            {sites.map((site, index) => (
              <Fragment key={site}>
                {!isTop && index === 0 && <Group>{t('cosmos.pinned')}</Group>}
                {!isTop && index === 1 && <Group>{t('cosmos.tabs')}</Group>}
                <Tab
                  aria-label={t(`cosmos.${PAGES[pageFor(site)].title}`)}
                  aria-pressed={session.tab === site}
                  $top={isTop}
                  onClick={() => selectTab(site)}
                >
                  <SiteIcon site={site} size={16} />
                  <CompactName>{t(`cosmos.${site}`)}</CompactName>
                  <ProfileName>{t(`cosmos.${PAGES[pageFor(site)].title}`)}</ProfileName>
                </Tab>
              </Fragment>
            ))}
          </Strip>
          <PreviewPage page={page} onFollow={() => navigate(!session.isReading)} />
          {isOpen && (
            <Palette role="group" aria-label={t('cosmos.palette')}>
              <Query>
                <ProductGlyph name="search" />
                <Input
                  autoFocus
                  value={query}
                  placeholder={t('cosmos.find')}
                  aria-label={t('cosmos.find')}
                  onChange={event => setQuery(event.target.value)}
                  onKeyDown={event => {
                    if (event.key === 'Enter' && results.length) {
                      selectTab(results[0])
                    }
                  }}
                />
                <Tool aria-label={t('cosmos.close')} onClick={closePalette}>
                  <ProductGlyph name="close" />
                </Tool>
              </Query>
              {results.map(site => (
                <Result key={site} onClick={() => selectTab(site)}>
                  <SiteIcon site={site} />
                  {t(`cosmos.${PAGES[pageFor(site)].title}`)}
                </Result>
              ))}
              {results.length === 0 && <Group>{t('cosmos.none')}</Group>}
            </Palette>
          )}
        </Body>
      </Frame>
      <Underlay>
        <PreviewControls
          position={position}
          address={address}
          profile={profile}
          onPosition={setPosition}
          onAddress={next => {
            setAddress(next)
            if (next === 'palette') {
              openPalette()
            } else {
              setIsOpen(false)
            }
          }}
          onProfile={changeProfile}
        />
        <Caption>
          <strong>{t('cosmos.preview')}</strong> {t('cosmos.hint')}
        </Caption>
      </Underlay>
    </Stage>
  )
}
