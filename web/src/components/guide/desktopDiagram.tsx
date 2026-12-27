import type { FC } from 'react'
import { useId } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { ProductShot } from '../productShot'

//
// Style.
//

const Desktop = tiwi.div`
  relative
  aspect-[8/5]
  overflow-hidden
  [container-type:inline-size]
`

const Landscape = tiwi.svg`
  absolute
  inset-0
  size-full
`

const Window = tiwi.div`
  absolute
  inset-x-[21%]
  top-[19%]
  overflow-hidden
  rounded-[1.1cqi]
  shadow-[0_1cqi_3cqi_#0005,0_0_0_.06cqi_#0006]
  [&_figure]:m-[-2.48%]
`

const Menu = tiwi.div`
  absolute
  inset-x-0
  top-0
  flex
  h-[3.3cqi]
  items-center
  gap-[1.65cqi]
  bg-black
  px-[1.5cqi]
  text-[1.45cqi]
  font-medium
  text-[color:var(--color-on-accent)]
`

const SystemMark = tiwi.svg`
  size-[1.65cqi]
`

const Indicators = tiwi.svg`
  ms-auto
  w-[10.2cqi]
`

const Dock = tiwi.svg`
  absolute
  inset-x-[31%]
  bottom-[1.75%]
  w-[38%]
  rounded-[1.65cqi]
  bg-[light-dark(#fffdf5df,#19181aeb)]
  p-[.82cqi]
  text-primary
  shadow-[0_.2cqi_1cqi_#0004,inset_0_0_0_.1cqi_#ffffff40]
`

//
// Component.
//

export const DesktopDiagram: FC = () => {
  const t = useTranslations()
  const sky = useId()
  const slope = useId()

  return (
    <Desktop role="img" aria-label={t('guide.desktop.alt')} dir="ltr">
      <Landscape viewBox="0 0 800 500" aria-hidden="true">
        <defs>
          <linearGradient id={sky} x2="0" y2="1">
            <stop stopColor="#839da9" />
            <stop offset=".56" stopColor="#f0d9b8" />
          </linearGradient>
          <linearGradient id={slope} x2="1" y2=".4">
            <stop stopColor="#e1ae63" />
            <stop offset="1" stopColor="#8a5030" />
          </linearGradient>
        </defs>
        <path fill={`url(#${sky})`} d="M0 0H800V500H0Z" />
        <circle cx="683" cy="142" r="35" fill="#fff1d4" />
        <path fill="#b0a59c" d="M0 174Q152 145 321 255T800 180V500H0Z" />
        <path fill="#857773" d="M0 232Q120 280 366 294T800 230V500H0Z" />
        <path fill={`url(#${slope})`} d="M0 208C188 241 194 389 800 267V500H0Z" />
        <path fill="#584747" d="M0 326Q200 417 506 359T800 306V500H0Z" />
        <path fill="#343439" d="M0 294C202 392 270 466 800 368V500H0Z" />
        <path fill="#1f242d" d="M0 459Q300 355 800 476V500H0Z" />
      </Landscape>
      <Menu>
        <SystemMark viewBox="0 0 16 16" stroke="currentColor" strokeWidth="2" aria-hidden="true">
          <path d="M8 0v16M1 4l14 8M1 12l14-8" />
        </SystemMark>
        <strong>{t('guide.files.titleShort')}</strong>
        <span>{t('guide.desktop.file')}</span>
        <span>{t('guide.desktop.edit')}</span>
        <span>{t('guide.desktop.view')}</span>
        <span>{t('guide.desktop.go')}</span>
        <Indicators viewBox="0 0 104 20" fill="currentColor" aria-hidden="true">
          <circle cx="6" cy="10" r="4.5" fill="#5cce84" />
          <circle cx="21" cy="10" r="4.5" fill="#f0b100" />
          <g stroke="currentColor" strokeWidth="2.3" fill="none">
            <path d="M37 6q10-9 20 0m-17 4q7-6 14 0m-11 4q4-4 8 0" />
            <rect x="73" y="3" width="26" height="14" rx="3.5" />
            <path d="M103 8v4" />
          </g>
          <circle cx="47" cy="17" r="1.7" />
          <rect x="76" y="6" width="17" height="8" rx="1.5" />
        </Indicators>
        {t('guide.desktop.time')}
      </Menu>
      <Window>
        <ProductShot shotId="files" alt={t('guide.files.alt')} isFramed={false} isPriority />
      </Window>
      <Dock viewBox="0 0 318 42" stroke="currentColor" strokeWidth="2.1" strokeLinejoin="round" strokeLinecap="round" fill="none" aria-hidden="true">
        <g fill="currentColor" stroke="none">
          {[8, 19, 30].map(x => [10, 21, 32].map(y => <circle key={`${x}-${y}`} cx={x} cy={y} r="3.6" />))}
        </g>
        <path fill="#efb233" stroke="#bf8516" d="M51 34V9h12l4 5h16v20Z" />
        <path stroke="#aa7519" d="M51 18h32" />
        <circle cx="113" cy="21" r="16" />
        <path d="M97 21h32m-16-16q-16 16 0 32 16-16 0-32Z" />
        <rect x="144" y="9" width="30" height="24" rx="2" />
        <path d="m145 29 9-10 6 7 4-3 9 9" />
        <circle cx="165" cy="16" r="2.5" />
        <path d="M190 8h29v26h-29zm0 0 14.5 15L219 8" />
        <circle cx="250" cy="21" r="13" />
        <circle cx="250" cy="21" r="5" />
        {[0, 45, 90, 135].map(angle => (
          <path key={angle} transform={`rotate(${angle} 250 21)`} d="M250 4v4m0 26v4" strokeWidth="4" />
        ))}
        <path d="M277 3v36" opacity=".3" />
        <path d="M288 11h25m-22 1 2 24h16l2-24m-15-5h10m-8 10 1 14m5 0 1-14" />
      </Dock>
    </Desktop>
  )
}
