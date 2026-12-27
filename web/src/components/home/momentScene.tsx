import { useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { MenuBar } from './menuBar'
import { Replay } from './replay'

//
// Props.
//

interface MomentSceneProps {
  readonly moment: 'film' | 'call' | 'drive' | 'recipes'
}

//
// Style.
//

const Film = tiwi.div`
  hv-film
`

const Progress = tiwi.div`
  hv-film-progress
`

const Call = tiwi.div`
  hv-call
`

const Light = tiwi.span`
  hv-light
`

const Indicator = tiwi.div`
  hv-mic
`

const Glyph = tiwi.svg`
  size-4
`

const Deck = tiwi.div`
  hv-window
  hv-deck
`

const Drive = tiwi.div`
  hv-window
  hv-drive
`

const Title = tiwi.div`
  hv-titlebar
`

const Slide = tiwi.div`
  hv-slide
`

const File = tiwi.div`
  hv-slide-file
`

const Dialog = tiwi.div`
  hv-dialog
`

const Actions = tiwi.div`
  hv-buttons
`

const Action = tiwi(Button)`
  hv-button
`

const Default = tiwi(Button)`
  hv-button
  hv-default
`

const Recipes = tiwi(Button)`
  hv-recipes
`

//
// Component.
//

export const MomentScene: FC<MomentSceneProps> = props => {
  const { moment } = props
  const t = useTranslations()
  const [state, setState] = useState<'initial' | 'waiting' | 'allowed' | 'resolved'>('initial')
  const isInitial = state === 'initial'
  const resolve = () => setState('resolved')

  return (
    <>
      {moment !== 'call' && (
        <MenuBar
          app={t(moment === 'drive' && !isInitial ? 'home.scene.slides' : 'home.scene.files')}
          clock={t('home.scene.clock')}
        >
          {state === 'allowed' && <Recipes type="button" onClick={resolve}>{t('home.scene.recipes')}</Recipes>}
        </MenuBar>
      )}
      {moment === 'film' && state !== 'resolved' && (
        <Film data-windowed={!isInitial}>
          {!isInitial && <Default type="button" onClick={resolve}>{t('home.scene.close')}</Default>}
          <Progress aria-hidden="true" />
        </Film>
      )}
      {moment === 'call' && (
        <Call>
          {t('home.scene.call')}
          {isInitial && (
            <Indicator>
              <Light />
              <Glyph viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" aria-hidden="true">
                <rect x="5.5" y="1" width="5" height="9" rx="2.5" />
                <path d="M3 7.5a5 5 0 0 0 10 0M8 13v2" />
              </Glyph>
            </Indicator>
          )}
        </Call>
      )}
      {moment === 'drive' && (
        <>
          <Deck data-front={!isInitial}>
            <Title>{t(isInitial ? 'home.scene.slides' : 'home.scene.deck')}</Title>
            <Slide>{t('home.scene.deck')}</Slide>
          </Deck>
          <Drive>
            <Title>{t('home.scene.drive')}</Title>
            <File>{t('home.scene.deck')}</File>
          </Drive>
        </>
      )}
      {isInitial ? (
        <Dialog role="group" aria-labelledby={`question-${moment}`}>
          <p id={`question-${moment}`}>{t(`home.${moment}.dialog`)}</p>
          <Actions>
            {moment === 'film' && <Action type="button" onClick={() => setState('waiting')}>{t('home.scene.wait')}</Action>}
            {moment === 'recipes' && <Action type="button" onClick={resolve}>{t('home.deny')}</Action>}
            {moment === 'recipes' ? (
              <Default type="button" onClick={() => setState('allowed')}>{t('home.allow')}</Default>
            ) : (
              <Default type="button" onClick={resolve}>
                {t(moment === 'film' ? 'home.scene.close' : moment === 'call' ? 'home.scene.off' : 'home.scene.show')}
              </Default>
            )}
          </Actions>
        </Dialog>
      ) : (
        <Replay onReplay={() => setState('initial')} />
      )}
    </>
  )
}
