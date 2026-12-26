import type { FC } from 'react'
import tiwi from 'tiwi'
import { useTranslations } from '../../../i18n'
import { ProductGlyph } from '../productGlyph'

//
// Constants.
//

const COLORS = ['#ffac78', '#fd795f', '#c681a9', '#735a95', '#323361'] as const

//
// Props.
//

export type PageId = 'mountain' | 'notes' | 'prism' | 'code'

interface PreviewPageProps {
  readonly page: PageId
}

//
// Style.
//

const Canvas = tiwi.div`
  relative
  size-full
  overflow-hidden
  [container-type:size]
  text-start
`

const Cover = tiwi.div`
  absolute
  inset-0
  flex
  flex-col
  justify-between
  bg-cover
  bg-center
  px-[6cqw]
  py-[7cqh]
  text-white
  ${{
    page: {
      mountain: `cosmos-mountain`,
      prism: `cosmos-prism`,
    },
  }}
`

const Masthead = tiwi.div`
  flex
  items-center
  justify-between
  gap-1
`

const Mast = tiwi.div`
  flex
  items-center
  gap-[0.35em]
  text-[clamp(13px,2.9cqw,27px)]
  font-semibold
  tracking-[-0.05em]
  [&_svg]:size-[1.3em]
`

const Folio = tiwi.span`
  whitespace-pre-wrap
  font-mono
  text-[clamp(8px,1.35cqw,13px)]
  tracking-[0.08em]
  [@container(width<300px)]:hidden
`

const Headline = tiwi.div`
  mb-[7cqh]
  leading-none
`

const Title = tiwi.p`
  my-[2cqh]
  font-serif
  text-[min(16cqw,27cqh)]
  tracking-[-0.065em]
  ${{
    study: `
      font-sans
      text-[min(12cqw,24cqh)]
      font-medium
    `,
  }}
`

const Deck = tiwi.p`
  text-[clamp(10px,2cqw,20px)]
  leading-snug
`

const Sheet = tiwi.div`
  size-full
  overflow-hidden
  bg-[#fffaf1]
  px-[9cqw]
  py-[6cqh]
  text-[#37281c]
  text-[clamp(10px,min(4.1cqw,4cqh),20px)]
  leading-snug
`

const DateLine = tiwi.p`
  mt-[6cqh]
  font-mono
  text-[0.68em]
  tracking-widest
  text-[#985322]
`

const NoteTitle = tiwi.p`
  mt-[2cqh]
  mb-[3cqh]
  font-serif
  text-[min(10cqw,10cqh)]
  leading-none
  tracking-tight
`

const Subhead = tiwi.p`
  mt-[4cqh]
  mb-[1cqh]
  font-semibold
  [@container(height<225px)]:hidden
`

const Item = tiwi.div`
  flex
  items-center
  gap-[0.6em]
  py-[0.15em]
  [&_svg]:size-[1em]
  [&_svg]:rounded-full
  [&_svg]:bg-amber-600
  [&_svg]:text-white
  [@container(height<225px)]:hidden
`

const Editor = tiwi.div`
  size-full
  bg-[#121528]
  p-[7cqw]
  font-mono
  text-[min(4.45cqw,4.9cqh)]
  leading-[1.55]
  text-[#bfcfff]
`

const FileName = tiwi.p`
  mb-[4cqh]
  text-white
`

const Comment = tiwi.p`
  text-[#8c96b6]
`

const StringLiteral = tiwi.div`
  flex
  items-center
  gap-[0.75em]
  ps-[2em]
  text-[#97e6c3]
`

const Chip = tiwi.span`
  inline-block
  size-[0.9em]
  rounded-[0.2em]
`

const Palette = tiwi.div`
  mt-[4cqh]
  flex
  h-[9cqh]
  overflow-hidden
  rounded-[1.2cqw]
`

const Swatch = tiwi.div`
  flex-1
`

//
// Component.
//

export const PreviewPage: FC<PreviewPageProps> = props => {
  const { page } = props
  const t = useTranslations()
  const isStudy = page === 'prism'

  return (
    <Canvas>
      {page === 'mountain' || isStudy ? (
        <Cover $page={page}>
          <Masthead>
            <Mast>
              <ProductGlyph name={page} />
              {t(isStudy ? 'cosmos.prism' : 'cosmos.journal')}
            </Mast>
            <Folio>{t(isStudy ? 'cosmos.series' : 'cosmos.issue')}</Folio>
          </Masthead>
          <Headline>
            {!isStudy && <Folio>{t('cosmos.italy')}</Folio>}
            <Title $study={isStudy}>{t(isStudy ? 'cosmos.glass' : 'cosmos.mountain')}</Title>
            {!isStudy && <Deck>{t('cosmos.cover')}</Deck>}
          </Headline>
        </Cover>
      ) : page === 'notes' ? (
        <Sheet>
          <Mast><ProductGlyph name="notes" />{t('cosmos.paper')}</Mast>
          <DateLine>{t('cosmos.notes.date')}</DateLine>
          <NoteTitle>{t('cosmos.notes.title')}</NoteTitle>
          {t('cosmos.notes.body')}
          <Subhead>{t('cosmos.notes.list')}</Subhead>
          {(['item1', 'item2', 'item3'] as const).map(item => (
            <Item key={item}>
              <ProductGlyph name="check" />
              {t(`cosmos.notes.${item}`)}
            </Item>
          ))}
        </Sheet>
      ) : (
        <Editor dir="ltr">
          <FileName>{t('cosmos.palette')}</FileName>
          <Comment>{t('cosmos.code.comment')}</Comment>
          {t('cosmos.code.start')}
          {COLORS.map(color => (
            <StringLiteral key={color}>
              <Chip style={{ backgroundColor: color }} />
              '{color}',
            </StringLiteral>
          ))}
          {t('cosmos.code.end')}
          <Palette aria-label={t('cosmos.code.preview')}>
            {COLORS.map(color => <Swatch key={color} style={{ backgroundColor: color }} />)}
          </Palette>
        </Editor>
      )}
    </Canvas>
  )
}
