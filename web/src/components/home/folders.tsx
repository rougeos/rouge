import { useState, type FC } from 'react'
import { Button } from '@base-ui/react/button'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useTranslations } from '../../i18n'
import { Replay } from '../scene/replay'

//
// Style.
//

const Section = tiwi.section`
  hv-chapter
  hv-folders
`

const Inner = tiwi.div`
  site-frame
`

const Intro = tiwi.div`
  hv-intro
`

const Eyebrow = tiwi.p`
  hv-eyebrow
`

const Heading = tiwi.h2`
  hv-heading
`

const Lead = tiwi.p`
  hv-lead
`

const Path = tiwi.code`
  hv-path
`

const Grid = tiwi.div`
  hv-cards
`

const Budget = tiwi.article`
  hv-card
  hv-budget
`

const Backup = tiwi.article`
  hv-card
  hv-backup
`

const Updates = tiwi.article`
  hv-card
  hv-updates
`

const Title = tiwi.h3`
  hv-card-title
`

const Body = tiwi.p`
  hv-body
`

const Home = tiwi.div`
  hv-window
  hv-home
`

const TitleBar = tiwi.div`
  hv-titlebar
`

const List = tiwi.div`
  hv-folders-list
`

const Folder = tiwi.code`
  hv-folder
`

const Apps = tiwi.div`
  hv-apps
`

const Item = tiwi.div`
  hv-app-row
`

const Dialog = tiwi.div`
  hv-dialog
`

const Note = tiwi.p`
  hv-note
`

const Actions = tiwi.div`
  hv-buttons
`

const Action = tiwi(Button)`
  hv-button
`

const Remove = tiwi(Button)`
  hv-button
  hv-remove
`

const Default = tiwi(Button)`
  hv-button
  hv-default
`

const Sheet = tiwi.div`
  hv-window
  hv-settings
`

const Drive = tiwi.strong`
  hv-drive-name
`

const Detail = tiwi.div`
  hv-detail
`

const Check = tiwi.svg`
  size-3.5
  shrink-0
`

const Prompt = tiwi.div`
  hv-prompt
`

const Status = tiwi.div`
  hv-success
`

const Notice = tiwi.div`
  hv-notification
`

const Systems = tiwi.div`
  hv-systems
`

const Slot = tiwi.div`
  hv-slot
`

const Version = tiwi.strong`
  hv-version
`

const Caption = tiwi.p`
  hv-keystone
`

//
// Component.
//

export const Folders: FC = () => {
  const t = useTranslations()
  const [removal, setRemoval] = useState<'pending' | 'cancel' | 'keep' | 'erase'>('pending')
  const [drive, setDrive] = useState<'pending' | 'later' | 'use'>('pending')
  const [isDismissed, setIsDismissed] = useState(false)

  return (
    <Section data-header-tone="auto" aria-labelledby="folders-title">
      <Inner>
        <Intro>
          <Eyebrow>{t('home.folders.eyebrow')}</Eyebrow>
          <Heading id="folders-title">{t('home.folders.title')}</Heading>
          <Lead>
            {t('home.folders.lead').split(/((?:user|apps|config)\/)/).map((part, index) =>
              index % 2 === 1 ? <Path key={part}>{part}</Path> : part
            )}
          </Lead>
        </Intro>
        <Grid>
          <Budget>
            <Title>{t('home.folders.goodbye')}</Title>
            <Body>{t('home.folders.remove', { brand: BRAND.name })}</Body>
            <Home>
              <TitleBar>{t('home.scene.home')}</TitleBar>
              <List>
                <Folder>user/</Folder>
                <Folder>apps/</Folder>
                <Folder>config/</Folder>
              </List>
              <Apps aria-live="polite">
                {(removal === 'pending' || removal === 'cancel') && (
                  <Item>{t('home.folders.budget')}<span>{t('home.lake.fileSize', { size: 48 })}</span></Item>
                )}
                {removal !== 'erase' ? (
                  <Item>{t('home.folders.data')}<span>{t('home.lake.fileSize', { size: 12 })}</span></Item>
                ) : (
                  <Item>{t('home.lake.count', { count: 0 })}</Item>
                )}
              </Apps>
            </Home>
            {removal === 'pending' ? (
              <Dialog>
                {t('home.folders.question')}
                <Note>{t('home.folders.note')}</Note>
                <Actions>
                  <Action type="button" onClick={() => setRemoval('cancel')}>{t('home.folders.cancel')}</Action>
                  <Remove type="button" onClick={() => setRemoval('erase')}>{t('home.folders.erase')}</Remove>
                  <Default type="button" onClick={() => setRemoval('keep')}>{t('home.folders.keep')}</Default>
                </Actions>
              </Dialog>
            ) : <Replay onReplay={() => setRemoval('pending')} />}
          </Budget>
          <Backup>
            <Title>{t('home.folders.coffee')}</Title>
            <Body>{t('home.folders.backup')}</Body>
            <Sheet>
              <TitleBar>{t('home.folders.rewind')}</TitleBar>
              <Drive>{t('home.folders.drive')}</Drive>
              {(['encryption', 'format'] as const).map(detail => (
                <Detail key={detail}>
                  {t(`home.folders.${detail}`)}
                  <Check viewBox="0 0 14 14" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
                    <path d="m2 7 3.5 3.5 6.5-7" />
                  </Check>
                </Detail>
              ))}
              {drive === 'pending' ? (
                <Prompt>
                  {t('home.folders.prompt')}
                  <Actions>
                    <Action type="button" onClick={() => setDrive('later')}>{t('home.folders.later')}</Action>
                    <Default type="button" onClick={() => setDrive('use')}>{t('home.folders.use')}</Default>
                  </Actions>
                </Prompt>
              ) : (
                <Status role="status">
                  {drive === 'use' && t('home.folders.complete')}
                  <Replay onReplay={() => setDrive('pending')} />
                </Status>
              )}
            </Sheet>
          </Backup>
          <Updates>
            <div>
              <Title>{t('home.folders.waiting')}</Title>
              <Body>{t('home.folders.updates')}</Body>
              <Body>{t('home.folders.understudy')}</Body>
            </div>
            <Systems>
              {!isDismissed && (
                <Notice>
                  {t('home.folders.notification')}
                  <Default type="button" onClick={() => setIsDismissed(true)}>{t('home.folders.ok')}</Default>
                </Notice>
              )}
              <Slot>
                <Version>{t('home.folders.versionA')}</Version>
                <span>{t('home.folders.failed')}</span>
              </Slot>
              <Slot>
                <Version>{t('home.folders.versionB')}</Version>
                <span>{t('home.folders.running')}</span>
              </Slot>
            </Systems>
            <Caption>{t('home.folders.keystone')}</Caption>
          </Updates>
        </Grid>
      </Inner>
    </Section>
  )
}
