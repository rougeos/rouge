import { useState, type FC } from 'react'
import { RadioGroup } from '@base-ui/react/radio-group'
import { Radio } from '@base-ui/react/radio'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { CosmosWindow } from './cosmosWindow'
import type { Command, Position, Profile } from './demo'

//
// Style.
//

const Controls = tiwi.div`cx-controls`
const PositionGroup = tiwi(RadioGroup<Position>)`cx-segments`
const CommandGroup = tiwi(RadioGroup<Command>)`cx-segments`
const ProfileGroup = tiwi(RadioGroup<Profile>)`cx-segments`
const Option = tiwi(Radio.Root)`cx-segment`

//
// Component.
//

export const LayoutControls: FC = () => {
  const t = useTranslations()
  const [position, setPosition] = useState<Position>('left')
  const [command, setCommand] = useState<Command>('bar')
  const [profile, setProfile] = useState<Profile>('personal')

  return (
    <>
      <Controls>
        <PositionGroup aria-label={t('demo.tabs')} value={position} onValueChange={setPosition}>
          <Option value="left">{t('demo.left')}</Option>
          <Option value="top">{t('demo.top')}</Option>
        </PositionGroup>
        <CommandGroup aria-label={t('demo.command')} value={command} onValueChange={setCommand}>
          <Option value="bar">{t('demo.bar')}</Option>
          <Option value="palette">{t('demo.palette')}</Option>
        </CommandGroup>
        <ProfileGroup aria-label={t('demo.profile')} value={profile} onValueChange={setProfile}>
          <Option value="personal">{t('demo.personal')}</Option>
          <Option value="work">{t('demo.work')}</Option>
          <Option value="studio">{t('demo.studio')}</Option>
        </ProfileGroup>
      </Controls>
      <CosmosWindow scene="hero" position={position} command={command} profile={profile} onProfile={setProfile} />
    </>
  )
}
