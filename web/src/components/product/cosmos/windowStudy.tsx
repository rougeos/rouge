import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'
import { PreviewPage, type PageId } from './previewPage'
import { TabIcon } from './tabIcon'

//
// Props.
//

interface WindowStudyProps {
  readonly page: PageId
  readonly layout: 'sidebar' | 'top' | 'split' | 'compact'
}

//
// Style.
//

const Window = tiwi.div`
  cosmos-window
  size-full
  overflow-hidden
  rounded-[1.8em]
  p-[0.8em]
  [container-type:inline-size]
  [&_svg]:size-[1.3em]
`

const Tools = tiwi.div`
  flex
  h-[6cqw]
  items-center
  gap-[1.6cqw]
  px-[1.5cqw]
  pb-[1cqw]
  text-[1.7cqw]
`

const Lights = tiwi.span`
  size-[1.6cqw]
  rounded-full
  bg-[#ff6259]
  shadow-[2.7cqw_0_#ffb82e,5.4cqw_0_#38c64e]
  me-[7cqw]
`

const Address = tiwi.span`
  mx-auto
  flex
  h-[4cqw]
  w-[55%]
  items-center
  justify-center
  gap-[1cqw]
  rounded-[1.3cqw]
  bg-surface-1/80
  text-[1.5cqw]
  shadow-xs
`

const View = tiwi.div`
  flex
  h-[calc(100%-6cqw)]
  gap-[0.8cqw]
  ${{
    horizontal: `flex-col`,
  }}
`

const List = tiwi.div`
  flex
  gap-[0.6cqw]
  text-[1.68cqw]
  ${{
    sidebar: `
      w-[25cqw]
      flex-col
    `,
  }}
`

const Entry = tiwi.div`
  flex
  items-center
  gap-[0.65em]
  rounded-[1cqw]
  p-[0.85em]
  font-medium
  ${{
    selected: `
      bg-surface-1
      shadow-sm
    `,
    horizontal: `flex-1`,
  }}
`

const Page = tiwi.div`
  min-h-0
  min-w-0
  flex-1
  overflow-hidden
  rounded-[1.2cqw]
`

//
// Component.
//

export const WindowStudy: FC<WindowStudyProps> = props => {
  const { page, layout } = props
  const t = useTranslations()

  return (
    <Window aria-hidden="true">
      <Tools>
        <Lights />
        <ProductGlyph name="back" />
        <ProductGlyph name="next" />
        <Address>
          <ProductGlyph name="lock" />
          {t(`cosmos.${page}.url`)}
        </Address>
        <ProductGlyph name="split" />
      </Tools>
      <View $horizontal={layout === 'top'}>
        {(layout === 'sidebar' || layout === 'top') && (
          <List $sidebar={layout === 'sidebar'}>
            {(['mountain', 'notes', 'prism', 'code'] as const).map(id => (
              <Entry key={id} $selected={id === page} $horizontal={layout === 'top'}>
                <TabIcon page={id} />
                {t(`cosmos.${id}`)}
              </Entry>
            ))}
          </List>
        )}
        <Page><PreviewPage page={page} /></Page>
        {layout === 'split' && <Page><PreviewPage page="notes" /></Page>}
      </View>
    </Window>
  )
}
