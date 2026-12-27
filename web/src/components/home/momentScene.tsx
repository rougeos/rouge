import { useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { MenuBar } from '../scene/menuBar'
import { Replay } from '../scene/replay'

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

const Still = tiwi.img`
  hv-film-still
`

const Progress = tiwi.div`
  hv-film-progress
`

const Call = tiwi.div`
  hv-call
`

const Video = tiwi.img`
  hv-video
`

const CallBar = tiwi.div`
  hv-call-bar
`

const CallIcons = tiwi.svg`
  h-5
  w-24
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

const Cookbook = tiwi.div`
  hv-window
  hv-cookbook
`

const Recipe = tiwi.div`
  hv-recipe
`

const Ingredients = tiwi.ul`
  hv-ingredients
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
  const app = moment === 'recipes' && isInitial ? 'recipes' : moment === 'drive' && !isInitial ? 'slides' : 'files'
  const resolve = () => setState('resolved')

  return (
    <>
      {moment !== 'call' && (
        <MenuBar app={t(`home.scene.${app}`)} clock={t('home.scene.clock')}>
          {state === 'allowed' && <Recipes type="button" onClick={resolve}>{t('home.scene.recipes')}</Recipes>}
        </MenuBar>
      )}
      {moment === 'film' && state !== 'resolved' && (
        <Film data-windowed={!isInitial}>
          <Still src="/home/film-cellar.webp" width={1152} height={864} loading="lazy" alt={t('home.scene.cellar')} />
          {!isInitial && <Default type="button" onClick={resolve}>{t('home.scene.close')}</Default>}
          <Progress aria-hidden="true" />
        </Film>
      )}
      {moment === 'call' && (
        <Call>
          <Video src="/home/sister-call.webp" width={1152} height={864} loading="lazy" alt={t('home.scene.platform')} />
          <CallBar>
            {t('home.scene.call')}
            <CallIcons viewBox="0 0 96 20" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
              <rect x="7" y="2" width="6" height="10" rx="3" />
              <path d="M4 9a6 6 0 0 0 12 0M10 15v3M7 18h6" />
              {!isInitial && <path d="M2 2l16 16" />}
              <rect x="39" y="4" width="12" height="12" rx="2" />
              <path d="m51 8 5-3v10l-5-3" />
              <path d="M77 11q9-9 18 0l-3 3-3-2v-2a11 11 0 0 0-6 0v2l-3 2Z" />
            </CallIcons>
          </CallBar>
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
      {moment === 'recipes' && isInitial && (
        <Cookbook>
          <Title>{t('home.scene.recipes')}</Title>
          <Recipe>
            <strong>{t('home.scene.risotto')}</strong>
            {t('home.scene.servings')}
          </Recipe>
          <Ingredients>
            <li>{t('home.scene.rice')}</li>
            <li>{t('home.scene.mushrooms')}</li>
            <li>{t('home.scene.stock')}</li>
          </Ingredients>
        </Cookbook>
      )}
      {isInitial ? (
        <Dialog role="group" aria-labelledby={`question-${moment}`}>
          <p id={`question-${moment}`}>{t(`home.${moment}.dialog`)}</p>
          <Actions>
            {moment === 'film' && <Action type="button" onClick={() => setState('waiting')}>{t('home.scene.wait')}</Action>}
            {moment === 'recipes' ? (
              <>
                <Default type="button" onClick={resolve}>{t('home.deny')}</Default>
                <Action type="button" onClick={() => setState('allowed')}>{t('home.allow')}</Action>
              </>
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
