import type { FC } from 'react'
import { createFileRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import { AgentStory } from '../components/home/agentStory'
import { Closing } from '../components/home/closing'
import { Craft } from '../components/home/craft'
import { Folders } from '../components/home/folders'
import { GroundRules } from '../components/home/groundRules'
import { Hero } from '../components/home/hero'
import { DEFAULT_LOCALE, translate } from '../i18n'
import homeCss from '../styles/home.css?url'

//
// Style.
//

const Page = tiwi.div`
  home-v2
`

//
// Component.
//

const HomePage: FC = () => (
  <Page>
    <Hero />
    <GroundRules />
    <AgentStory />
    <Folders />
    <Craft />
    <Closing />
  </Page>
)

export const Route = createFileRoute('/')({
  head: () => {
    const title = translate(DEFAULT_LOCALE, 'home.title', { brand: BRAND.name })
    const description = translate(DEFAULT_LOCALE, 'home.description')
    return {
      meta: [
        { title },
        { name: 'description', content: description },
        { property: 'og:title', content: title },
        { property: 'og:description', content: description },
      ],
      links: [{ rel: 'stylesheet', href: homeCss }],
    }
  },
  component: HomePage,
})
