import type { FC } from 'react'
import { Button } from '@base-ui/react/button'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../../brand'
import { useLocale } from '../../i18n'
import { CHAPTERS, chapterFor } from './chapters'
import { GuideFigure } from './guideFigure'
import { GuideMark } from './guideMark'
import { ShortcutTable } from './shortcutTable'

//
// Constants.
//

const TITLES = [
  'guide.intro.title', 'guide.contents',
  'guide.desktop.title', 'guide.desktop.glance',
  'guide.launcher.title', 'guide.controls.title',
  'guide.files.titleShort', 'guide.peek.title',
  'guide.home.title', 'guide.remove.title',
  'guide.rules.title', 'guide.security.title',
  'guide.updates.title', 'guide.history.title',
  'guide.agents.title', 'guide.undo.title',
  'guide.keys.title', 'guide.colophon.title',
] as const

const RULES = ['return', 'indicators', 'drive', 'background', 'stall'] as const
const PLACES = [
  ['guide.places.launcher', 'guide.places.launcherText', 6],
  ['guide.files.titleShort', 'guide.places.filesText', 8],
  ['guide.places.peek', 'guide.places.peekText', 9],
  ['guide.rewind.tab', 'guide.places.rewindText', 15],
  ['guide.security.keyring', 'guide.places.keyringText', 13],
  ['guide.agents.tab', 'guide.places.agentsText', 16],
] as const

//
// Props.
//

interface GuidePageProps {
  readonly number: number
  readonly onTurn: (number: number) => void
}

//
// Style.
//

const Paper = tiwi.article`
  guide-page
  flex
  h-full
  flex-col
  pt-[5cqi]
  pb-[4.5cqi]
  text-primary
`

const Running = tiwi.div`
  mb-[5cqi]
  border-b
  border-line-2
  pb-[2.2cqi]
  text-[length:var(--small)]
  font-medium
  text-secondary
  ${{
    recto: 'text-end',
  }}
`

const Folio = tiwi.div`
  mt-auto
  flex
  items-center
  gap-2
  pt-[3cqi]
  font-mono
  text-xs
  text-secondary
  before:h-px
  before:w-5
  before:bg-[var(--foil)]
  ${{
    recto: 'flex-row-reverse',
  }}
`

const ChapterNumber = tiwi.div`
  mb-[2cqi]
  text-[clamp(2.35rem,9cqi,3.3rem)]
  leading-none
  font-light
  tracking-[-.065em]
  text-secondary
`

const Title = tiwi.h2`
  mb-[var(--gap)]
  text-[clamp(1.55rem,5.8cqi,2.1rem)]
  leading-[1.09]
  font-semibold
  tracking-[-.045em]
  text-balance
  ${{
    opening: 'text-[clamp(1.7rem,6.24cqi,2.25rem)]',
  }}
`

const Lead = tiwi.p`
  text-[1.3em]
  leading-[1.36]
  tracking-[-.03em]
`

const Subtitle = tiwi.h3`
  mb-1
  text-[1.04em]
  font-semibold
  tracking-[-.02em]
`

const Section = tiwi.section`
  mt-[var(--gap)]
`

const Note = tiwi.aside`
  border-y
  border-line-2
  py-[3cqi]
  text-[.91em]
  ${{
    framed: `
      border-x
      px-[3cqi]
    `,
  }}
`

const Tail = tiwi.div`
  mt-auto
  pt-[var(--gap)]
`

const Hint = tiwi.p`
  mt-[4cqi]
  text-[length:var(--small)]
  text-secondary
  ${{
    keyboard: `
      hidden
      min-[60rem]:block
    `,
    touch: 'min-[60rem]:hidden',
  }}
`

const List = tiwi.nav`
  flex
  flex-1
  flex-col
  divide-y
  divide-line-1
  border-y
  border-line-1
`

const Entry = tiwi(Button)`
  flex
  flex-1
  items-baseline
  gap-[3cqi]
  py-[2cqi]
  text-start
  hover:bg-fill-1
`

const Numeral = tiwi.span`
  font-mono
  text-[length:var(--small)]
  text-secondary
`

const EntryText = tiwi.span`
  flex-1
  text-[1.06em]
  leading-tight
  font-semibold
  tracking-[-.025em]
`

const Summary = tiwi.span`
  mt-1
  block
  text-[length:var(--small)]
  leading-snug
  font-normal
  tracking-normal
  text-secondary
`

const EntryPage = tiwi.span`
  font-mono
  text-[.95em]
`

const Equation = tiwi.div`
  mt-[var(--gap)]
  flex
  items-center
  justify-between
  border-y
  border-line-2
  py-[2.8cqi]
  font-mono
  text-[1.2em]
`

const Rules = tiwi.ol`
  divide-y
  divide-line-1
`

const Rule = tiwi.li`
  flex
  gap-[4cqi]
  py-[2.35cqi]
  first:pt-0
  last:pb-0
`

const Steps = tiwi.ol`
  list-decimal
  space-y-2
  ps-5
  marker:font-medium
  marker:text-secondary
`

const Sample = tiwi.blockquote`
  mt-[var(--gap)]
  border-s-2
  border-[var(--foil)]
  ps-[4cqi]
  text-[1.19em]
  leading-snug
  tracking-[-.025em]
`

const Destination = tiwi(Button)`
  flex
  min-h-[1.65rem]
  w-full
  items-baseline
  gap-2
  py-0.5
  text-start
  text-[.9em]
  hover:underline
  underline-offset-2
`

const Name = tiwi.span`
  w-[24%]
  shrink-0
  font-medium
`

const Links = tiwi.div`
  flex
  flex-wrap
  gap-x-5
  gap-y-2
  text-[length:var(--small)]
  font-medium
`

const Reference = tiwi(Link)`
  inline-block
  py-1.5
  underline
  decoration-line-3
  underline-offset-4
  hover:decoration-current
`

const ClosingMark = tiwi.div`
  my-[6cqi]
`

const CloseBook = tiwi(Button)`
  mb-[4cqi]
  flex
  min-h-11
  items-center
  gap-2
  font-medium
  underline-offset-4
  hover:underline
`

//
// Component.
//

export const GuidePage: FC<GuidePageProps> = props => {
  const { number, onTurn } = props
  const { localize, t } = useLocale()
  const chapter = chapterFor(number)
  const isRecto = number % 2 === 1
  const isOpening = chapter?.page === number
  const brand = BRAND.name

  return (
    <Paper data-page={number} aria-label={t(TITLES[number - 2])}>
      <Running $recto={isRecto}>
        {isRecto && chapter ? t(`guide.${chapter.id}.title`) : t('guide.running', { brand })}
      </Running>
      {isOpening && <ChapterNumber>{String(CHAPTERS.indexOf(chapter) + 1).padStart(2, '0')}</ChapterNumber>}
      <Title $opening={isOpening || number <= 3}>{t(TITLES[number - 2])}</Title>

      {number === 2 && (
        <>
          <Lead>{t('guide.intro.first')}</Lead>
          <Section>{t('guide.intro.second')}</Section>
          <Tail>
            <Note>
              <Subtitle>{t('guide.intro.notice')}</Subtitle>
              {t('guide.intro.status', { brand })}
            </Note>
            <Hint $keyboard>{t('guide.intro.hint')}</Hint>
            <Hint $touch>{t('guide.intro.touch')}</Hint>
          </Tail>
        </>
      )}
      {number === 3 && (
        <List aria-label={t('guide.contents')}>
          {CHAPTERS.map((entry, index) => (
            <Entry key={entry.id} onClick={() => onTurn(entry.page)}>
              <Numeral>{String(index + 1).padStart(2, '0')}</Numeral>
              <EntryText>
                {t(`guide.${entry.id}.title`)}
                <Summary>{t(`guide.${entry.id}.subtitle`)}</Summary>
              </EntryText>
              <EntryPage>{entry.page}</EntryPage>
            </Entry>
          ))}
        </List>
      )}
      {number === 4 && (
        <>
          <p>{t('guide.desktop.intro')}</p>
          <Section>
            <Subtitle>{t('guide.desktop.top')}</Subtitle>
            {t('guide.desktop.topText')}
          </Section>
          <Section>
            <Subtitle>{t('guide.desktop.middle')}</Subtitle>
            {t('guide.desktop.middleText')}
          </Section>
          <Section>
            <Subtitle>{t('guide.desktop.dock')}</Subtitle>
            {t('guide.desktop.bottomText')}
          </Section>
          <Tail><Note>{t('guide.desktop.restart')}</Note></Tail>
        </>
      )}
      {number === 5 && <GuideFigure id="desktop" />}
      {number === 6 && (
        <>
          <p>{t('guide.launcher.open')}</p>
          <Section>{t('guide.launcher.search')}</Section>
          <Equation>
            {t('guide.launcher.example')}
            <strong>{t('guide.launcher.result')}</strong>
          </Equation>
          <Section>
            <Subtitle>{t('guide.launcher.switch')}</Subtitle>
            {t('guide.launcher.switchText')}
          </Section>
          <Section>
            <Subtitle>{t('guide.launcher.sleep')}</Subtitle>
            {t('guide.launcher.sleepText')}
          </Section>
        </>
      )}
      {number === 7 && (
        <>
          <p>{t('guide.controls.command')}</p>
          <Section>{t('guide.controls.trackpad')}</Section>
          <Section>
            <Subtitle>{t('guide.controls.first')}</Subtitle>
            <ShortcutTable />
          </Section>
        </>
      )}
      {number === 8 && (
        <>
          <p>{t('guide.files.intro')}</p>
          <Section><GuideFigure id="files" /></Section>
          <Section>{t('guide.files.favorites')}</Section>
        </>
      )}
      {number === 9 && (
        <>
          <p>{t('guide.peek.body')}</p>
          <Section>{t('guide.peek.preview')}</Section>
          <Section><GuideFigure id="preview" /></Section>
        </>
      )}
      {number === 10 && (
        <>
          <p>{t('guide.home.intro')}</p>
          <Section><GuideFigure id="folders" /></Section>
          <Section>{t('guide.home.example')}</Section>
        </>
      )}
      {number === 11 && (
        <>
          <p>{t('guide.remove.body')}</p>
          <Section>
            <Subtitle>{t('guide.remove.keep')}</Subtitle>
            {t('guide.remove.keepText')}
          </Section>
          <Section>
            <Subtitle>{t('guide.remove.delete')}</Subtitle>
            {t('guide.remove.deleteText')}
          </Section>
          <Tail>
            <Note>
              <Subtitle>{t('guide.remove.shared')}</Subtitle>
              {t('guide.remove.sharedText')}
            </Note>
          </Tail>
        </>
      )}
      {number === 12 && (
        <Rules>
          {RULES.map((rule, index) => (
            <Rule key={rule}>
              <Numeral>{index + 1}</Numeral>
              {t(`guide.rules.${rule}`)}
            </Rule>
          ))}
        </Rules>
      )}
      {number === 13 && (
        <>
          <Subtitle>{t('guide.security.keystone')}</Subtitle>
          <p>{t('guide.security.system')}</p>
          <Section>{t('guide.security.folder')}</Section>
          <Section><Note>{t('guide.security.example')}</Note></Section>
          <Section>
            <Subtitle>{t('guide.security.keyring')}</Subtitle>
            {t('guide.security.signIn')}
          </Section>
        </>
      )}
      {number === 14 && (
        <>
          <p>{t('guide.updates.body')}</p>
          <Section><GuideFigure id="versions" /></Section>
          <Section>{t('guide.updates.rollback', { brand })}</Section>
          <Tail>
            <Note>
              <Subtitle>{t('guide.updates.note')}</Subtitle>
              <p>{t('guide.updates.noteText')}</p>
              <Reference to={localize(BRAND.helpPath)}>{t('guide.help')}</Reference>
            </Note>
          </Tail>
        </>
      )}
      {number === 15 && (
        <>
          <p>{t('guide.history.body')}</p>
          <Section>
            <Subtitle>{t('guide.history.file')}</Subtitle>
            <Steps>
              <li>{t('guide.history.first')}</li>
              <li>{t('guide.history.second')}</li>
              <li>{t('guide.history.third')}</li>
            </Steps>
          </Section>
          <Section>
            <Subtitle>{t('guide.history.backup')}</Subtitle>
            {t('guide.history.backupText')}
          </Section>
        </>
      )}
      {number === 16 && (
        <>
          <p>{t('guide.agents.intro')}</p>
          <Sample>{t('guide.agents.request')}</Sample>
          <Section>
            <Subtitle>{t('guide.agents.access')}</Subtitle>
            {t('guide.agents.accessText')}
          </Section>
          <Section>
            <Subtitle>{t('guide.agents.stop')}</Subtitle>
            {t('guide.agents.stopText')}
          </Section>
        </>
      )}
      {number === 17 && (
        <>
          <p>{t('guide.undo.check')}</p>
          <Section>{t('guide.undo.restore')}</Section>
          <Section>{t('guide.undo.limit')}</Section>
          <Tail>
            <Note $framed>
              <Subtitle>{t('guide.undo.developers')}</Subtitle>
              {t('guide.undo.workbench')}
            </Note>
          </Tail>
        </>
      )}
      {number === 18 && (
        <>
          <ShortcutTable isCompact />
          <Section>
            <Subtitle>{t('guide.keys.places')}</Subtitle>
            {PLACES.map(([name, description, page]) => (
              <Destination key={name} onClick={() => onTurn(page)}>
                <Name>{t(name)}</Name>
                {t(description)}
              </Destination>
            ))}
          </Section>
          <Tail>
            <Links>
              <Reference to={localize(BRAND.helpPath)}>{t('guide.help')}</Reference>
              <Reference to={localize('/rfds')}>{t('guide.decisions')}</Reference>
            </Links>
          </Tail>
        </>
      )}
      {number === 19 && (
        <>
          <ClosingMark><GuideMark isSmall /></ClosingMark>
          <p>{t('guide.colophon.license', { brand, license: BRAND.license })}</p>
          <Section>{t('guide.colophon.status')}</Section>
          <Tail>
            <CloseBook onClick={() => onTurn(1)}>
              <svg width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor" aria-hidden="true">
                <path d="M7 3 2 8l5 5M2 8h9a4 4 0 0 1 0 8H8" />
              </svg>
              {t('guide.close')}
            </CloseBook>
            <Links>
              <Reference to={localize('/')}>{t('nav.overview')}</Reference>
              <Reference to={localize('/rfds')}>{t('guide.decisions')}</Reference>
            </Links>
          </Tail>
        </>
      )}
      <Folio $recto={isRecto}>{number}</Folio>
    </Paper>
  )
}
