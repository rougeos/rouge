import type { FC } from 'react'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useLocale } from '../../i18n'
import { GuideIcon } from './guideIcon'

//
// Constants.
//

const SHORTCUTS = [
  { id: 'launcher', keys: ['command', 'space'] },
  { id: 'close', keys: ['command', 'w'] },
  { id: 'lock', keys: ['control', 'command', 'q'] },
  { id: 'open', keys: ['command', 'o'] },
  { id: 'select', keys: ['command', 'a'] },
  { id: 'parent', keys: ['command', 'up'] },
] as const

//
// Style.
//

const Reference = tiwi.section`
  guide-width
  border-t
  border-line-1
  py-20
  sm:py-28
`

const Heading = tiwi.h2`
  text-[clamp(32px,4vw,48px)]
  font-semibold
  leading-tight
  tracking-[-0.035em]
`

const Note = tiwi.p`
  guide-muted
  mt-3
  max-w-[64ch]
  text-pretty
  leading-relaxed
`

const Keys = tiwi.dl`
  mt-7
  grid
  gap-x-12
  sm:grid-cols-2
  lg:grid-cols-3
`

const Binding = tiwi.div`
  flex
  items-center
  justify-between
  gap-3
  border-b
  border-line-1
  py-5
  font-medium
`

const Shortcut = tiwi.dd`
  flex
  gap-1.5
`

const Keycap = tiwi.kbd`
  guide-key
  grid
  h-9
  min-w-9
  place-items-center
  rounded-lg
  px-2
  font-sans
  text-base
`

const End = tiwi.div`
  mt-16
  flex
  flex-wrap
  items-end
  justify-between
  gap-6
`

const Links = tiwi.div`
  flex
  flex-wrap
  gap-5
`

const Link = tiwi.a`
  inline-flex
  min-h-11
  items-center
  gap-2
  text-sm
  font-semibold
  underline
  decoration-accent
  decoration-2
  underline-offset-4
  rtl:[&>svg]:-scale-x-100
`

//
// Component.
//

export const GuideReference: FC = () => {
  const { t, localize } = useLocale()

  return (
    <Reference>
      <Heading>{t('keys.title')}</Heading>
      <Note>{t('keys.note', { brand: BRAND.name })}</Note>
      <Keys>
        {SHORTCUTS.map(({ id, keys }) => (
          <Binding key={id}>
            <dt>{t(`keys.${id}`)}</dt>
            <Shortcut dir="ltr">
              {keys.map(key => (
                <Keycap key={key} aria-label={key === 'command' ? t('keys.commandName') : undefined}>
                  {t(`keys.${key}`)}
                </Keycap>
              ))}
            </Shortcut>
          </Binding>
        ))}
      </Keys>
      <End>
        <div>
          <strong>{t('brand.statusLabel')}</strong>
          <Note>{t('guide.status', { brand: BRAND.name })}</Note>
        </div>
        <Links>
          <Link href={localize('/rfds')}>{t('guide.records')}<GuideIcon name="arrow" /></Link>
          <Link href={localize(BRAND.helpPath)}>{t('nav.help')}<GuideIcon name="arrow" /></Link>
        </Links>
      </End>
    </Reference>
  )
}
