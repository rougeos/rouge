import { useState } from 'react'
import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { GuideIcon } from './guideIcon'

//
// Constants.
//

const SCENARIOS = ['day', 'install', 'remove', 'move'] as const
const FOLDERS = ['user', 'apps', 'config'] as const

//
// Style.
//

const Explorer = tiwi.div`
  grid
  gap-y-5
  lg:content-center
  lg:grid-rows-[auto_auto]
  lg:grid-cols-[7fr_5fr]
  lg:gap-x-16
`

const Scenarios = tiwi.div`
  lg:col-start-2
  lg:self-end
`

const Options = tiwi.div`
  flex
  flex-wrap
  gap-2
`

const Choice = tiwi.button`
  guide-action
  bg-fill-2
  hover:bg-fill-3
  aria-pressed:guide-primary
`

const Explanation = tiwi.p`
  mt-6
  text-pretty
  leading-relaxed
  min-h-[6.5em]
  lg:text-lg
  lg:leading-relaxed
`

const Tree = tiwi.div`
  guide-stage
  guide-sky
  grid
  gap-4
  p-5
  sm:p-10
  lg:col-start-1
  lg:row-span-2
  lg:row-start-1
  lg:p-12
`

const Root = tiwi.div`
  guide-label
  flex
  items-center
  gap-2
  pb-2
`

const Entry = tiwi.div`
  relative
  ms-5
  flex
  min-h-24
  items-center
  gap-4
  rounded-4xl
  p-4
  transition
  before:absolute
  before:-start-4
  before:bottom-1/2
  before:h-[calc(100%+1rem)]
  before:w-4
  before:rounded-es-lg
  before:border-s
  before:border-b
  before:border-line-2
  nth-2:before:h-[calc(50%+1rem)]
  sm:ms-8
  sm:gap-6
  sm:px-6

  ${{
    active: `
      guide-tile
      before:border-accent
      before:border-s-2
      before:border-b-2
    `,
  }}
`

const Folder = tiwi.div`
  guide-folder
  relative
  mt-2
  h-8
  w-11
  shrink-0
  rounded-md
  transition
  sm:h-11
  sm:w-16
  ${{
    idle: `
      opacity-60
      grayscale
    `,
  }}
`

const Path = tiwi.code`
  block
  text-base
  font-semibold
  sm:text-lg
`

const Contents = tiwi.p`
  guide-muted
  guide-pop
  mt-1
  text-sm
  leading-normal
  [overflow-wrap:anywhere]
  sm:text-base
`

const Afterword = tiwi.p`
  guide-muted
  border-t
  border-line-1
  pt-5
  text-base
  leading-relaxed
`

//
// Component.
//

export const HomeExplorer: FC = () => {
  const t = useTranslations()
  const [scenario, setScenario] = useState<(typeof SCENARIOS)[number]>('day')

  return (
    <Explorer>
      <Scenarios>
        <Options role="group" aria-label={t('homeDemo.choose')}>
          {SCENARIOS.map(key => (
            <Choice key={key} aria-pressed={scenario === key} onClick={() => setScenario(key)}>
              {t(`homeDemo.${key}`)}
            </Choice>
          ))}
        </Options>
        <Explanation role="status">{t(`homeDemo.${scenario}.detail`)}</Explanation>
      </Scenarios>
      <Tree>
        <Root><GuideIcon name="lock" />{t('homeDemo.root')}</Root>
        {FOLDERS.map(folder => {
          const isActive = scenario === 'move' || (scenario === 'day' ? folder === 'user' : folder === 'apps')
          const content = folder === 'apps' ? t(`homeDemo.apps.${scenario}`) : t(`homeDemo.${folder}`)
          return (
            <Entry key={folder} $active={isActive}>
              <Folder $idle={!isActive} aria-hidden="true" />
              <div>
                <Path dir="ltr">{t(`homeDemo.${folder}.path`)}</Path>
                <Contents key={content}>{content}</Contents>
              </div>
            </Entry>
          )
        })}
      </Tree>
      <Afterword>{t('homeDemo.access')}</Afterword>
    </Explorer>
  )
}
