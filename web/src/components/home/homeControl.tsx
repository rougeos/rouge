import { useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { DesktopBar } from './desktopBar'
import { HomeIcon } from './homeIcon'
import { HomeSection } from './homeSection'

//
// Constants.
//

const CASES = ['frozen', 'mic', 'drive', 'login'] as const

//
// Props.
//

interface HomeControlProps {
  readonly title: string
}

//
// Style.
//

const Layout = tiwi.div`
  grid
  items-center
  gap-6
  lg:grid-cols-[0.9fr_2fr]
  lg:gap-14
`

const Options = tiwi.div`
  grid
  grid-cols-2
  gap-2
  lg:grid-cols-1
  lg:gap-3
`

const Option = tiwi(Button)`
  flex
  min-w-0
  flex-col
  items-start
  gap-2
  rounded-3xl
  bg-surface-3
  p-3
  text-start
  text-sm
  font-medium
  tracking-[-0.01em]
  text-primary
  hover:bg-fill-2
  focus-visible:ring-4
  focus-visible:ring-focus-ring
  aria-pressed:bg-[light-dark(var(--color-accent),var(--color-accent-active))]
  sm:min-h-16
  sm:flex-row
  sm:items-center
  sm:gap-3
  sm:px-5
  sm:text-lg
  lg:min-h-20
`

const Symbol = tiwi.span`
  text-[24px]
`

const Screen = tiwi.div`
  overflow-hidden
  rounded-[28px]
  bg-[url(/home/lake.svg)]
  bg-cover
  bg-center
  motion-safe:transition-[background-position]
  motion-safe:duration-(--motion-move)

  ${{
    wide: `bg-[position:80%_center]`,
  }}
`

const Scene = tiwi.div`
  grid
  min-h-[clamp(350px,33vw,460px)]
  place-items-center
  px-4
  py-8
`

const Prompt = tiwi.div`
  w-full
  max-w-[350px]
  rounded-[22px]
  bg-surface-2
  p-6
  text-center
  shadow-floating
`

const App = tiwi.span`
  inline-flex
  text-[56px]
`

const Title = tiwi.h3`
  mt-3
  text-xl
  font-semibold
  tracking-[-0.02em]
  text-balance
`

const Body = tiwi.p`
  mt-2
  text-sm
  leading-snug
  text-pretty
  text-secondary
`

const Action = tiwi(Button)`
  mt-5
  min-h-11
  w-full
  rounded-xl
  bg-[light-dark(var(--color-accent),var(--color-accent-active))]
  px-2
  text-sm
  font-semibold
  text-primary
  hover:bg-[light-dark(#ffc131,#945600)]
  focus-visible:ring-4
  focus-visible:ring-focus-ring
`

//
// Component.
//

export const HomeControl: FC<HomeControlProps> = props => {
  const { title } = props
  const t = useTranslations()
  const [scenario, setScenario] = useState<typeof CASES[number]>('frozen')
  const [isResolved, setResolved] = useState(false)

  return (
    <HomeSection title={title} introduction={t('home.control.intro')}>
      <Layout>
        <Options role="group" aria-label={t('home.control.label')}>
          {CASES.map(item => (
            <Option
              key={item}
              aria-pressed={item === scenario}
              onClick={() => {
                setScenario(item)
                setResolved(false)
              }}
            >
              <Symbol><HomeIcon name={item} /></Symbol>
              {t(`home.control.${item}.label`)}
            </Option>
          ))}
        </Options>
        <Screen $wide={scenario === 'frozen' && !isResolved}>
          <DesktopBar
            app={isResolved && scenario !== 'mic' ? t('home.files') : t(`home.control.${scenario}.app`)}
            isRecording={isResolved && scenario === 'mic'}
          />
          <Scene>
            <Prompt>
              <App><HomeIcon name={isResolved ? 'check' : scenario} isTile /></App>
              <div aria-live="polite" aria-atomic="true">
                <Title>{t(`home.control.${scenario}.${isResolved ? 'result' : 'title'}`)}</Title>
                <Body>{t(`home.control.${scenario}.${isResolved ? 'detail' : 'body'}`)}</Body>
              </div>
              <Action onClick={() => setResolved(!isResolved)}>
                {isResolved ? t('home.control.replay') : t(`home.control.${scenario}.action`)}
              </Action>
            </Prompt>
          </Scene>
        </Screen>
      </Layout>
    </HomeSection>
  )
}
