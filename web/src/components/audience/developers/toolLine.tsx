import { useState, type FC } from 'react'
import { Tabs } from '@base-ui/react/tabs'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'

//
// Constants.
//

const TOOLS = ['apps', 'find_actions', 'run', 'read', 'look', 'act', 'wait'] as const

//
// Style.
//

const Root = tiwi(Tabs.Root)`
  av-tools
`

const List = tiwi(Tabs.List)`
  av-tool-list
`

const Tool = tiwi(Tabs.Tab)`
  av-tool
`

const Explanation = tiwi(Tabs.Panel)`
  av-explanation
`

//
// Component.
//

export const ToolLine: FC = () => {
  const t = useTranslations()
  const [tool, setTool] = useState('look')

  return (
    <Root value={tool} onValueChange={value => setTool(String(value))}>
      <List aria-label={t('developers.three.label')} activateOnFocus>
        {TOOLS.map(name => (
          <Tool key={name} value={name} onMouseEnter={() => setTool(name)}>{name}</Tool>
        ))}
      </List>
      {TOOLS.map(name => <Explanation key={name} value={name}>{t(`dev.${name}`)}</Explanation>)}
    </Root>
  )
}
