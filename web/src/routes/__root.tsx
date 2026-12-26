import type { FC, ReactNode } from 'react'
import { HeadContent, Outlet, Scripts, createRootRoute } from '@tanstack/react-router'
import tiwi from 'tiwi'
import { BRAND } from '../brand'
import appCss from '../styles/app.css?url'

//
// Props.
//

interface RootDocumentProps {
  readonly children: ReactNode
}

//
// Style.
//

const Body = tiwi.body`
  min-h-screen
  bg-surface-1
  text-primary
  antialiased
`

//
// Component.
//

const RootDocument: FC<RootDocumentProps> = props => {
  const { children } = props

  return (
    <html lang="en">
      <head>
        <HeadContent />
      </head>
      <Body>
        {children}
        <Scripts />
      </Body>
    </html>
  )
}

const RootComponent: FC = () => {
  return (
    <RootDocument>
      <Outlet />
    </RootDocument>
  )
}

export const Route = createRootRoute({
  head: () => ({
    meta: [
      { charSet: 'utf-8' },
      { name: 'viewport', content: 'width=device-width, initial-scale=1' },
      { title: BRAND.name },
      { name: 'description', content: BRAND.description },
    ],
    links: [{ rel: 'stylesheet', href: appCss }],
  }),
  component: RootComponent,
})
