import type { FC, ReactNode } from 'react'
import { Link } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND, type AudienceId } from '../../brand'
import { useLocale } from '../../i18n'

//
// Props.
//

interface ChapterProps {
  readonly name: `${AudienceId}.${'one' | 'two' | 'three' | 'four'}` | 'windows-switchers.pc'
  readonly layout: 'masthead' | 'rail' | 'centered'
  readonly canvas: 'paper' | 'stone' | 'obsidian'
  readonly detail?: ReactNode
  readonly children?: ReactNode
}

//
// Style.
//

const Band = tiwi.section`
  av-band
`

const Inner = tiwi.div`
  site-frame
  av-chapter
`

const Head = tiwi.div`
  av-head
`

const Label = tiwi.p`
  av-caption
`

const Title = tiwi.h2`
  av-title
`

const Lead = tiwi.p`
  av-lead
`

const Story = tiwi.div`
  av-story
`

const Scene = tiwi.div`
  av-scene
`

const Decisions = tiwi(Link)`
  av-link
`

//
// Component.
//

export function inlineCode(text: string) {
  return text.split('`').map((part, index) => index % 2 ? <code key={index}>{part}</code> : part)
}

export const Chapter: FC<ChapterProps> = props => {
  const { name, layout, canvas, detail, children } = props
  const { t, localize } = useLocale()
  const brand = BRAND.name
  const id = name === 'windows-switchers.pc' ? 'your-pc' : name.split('.')[1]

  return (
    <Band id={id} aria-labelledby={`${id}-title`} data-tone={canvas} data-header-tone={canvas === 'obsidian' ? canvas : undefined}>
      <Inner data-layout={layout}>
        <Head>
          {name !== 'windows-switchers.pc' ? <Label>{t(`${name}.label`)}</Label> : undefined}
          <Title id={`${id}-title`}>{inlineCode(t(`${name}.title`))}</Title>
        </Head>
        <Lead>{t(`${name}.lead`, { brand })}</Lead>
        {name !== 'windows-switchers.four' ? (
          <Story>
            <p>{inlineCode(t(`${name}.story`, { brand }))}</p>
            <div>
              <p>{inlineCode(t(`${name}.more`, { brand }))}</p>
              {name === 'developers.four' ? (
                <>
                  <p>{t('developers.four.end')}</p>
                  <Decisions to={localize('/rfds')}>{t('audience.rfds')}</Decisions>
                </>
              ) : undefined}
              {name === 'apple-fans.two' ? detail : undefined}
            </div>
          </Story>
        ) : undefined}
        {children ? <Scene>{children}</Scene> : undefined}
        {name === 'apple-fans.two' ? undefined : detail}
      </Inner>
    </Band>
  )
}
