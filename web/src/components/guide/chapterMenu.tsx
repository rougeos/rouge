import type { FC } from 'react'
import { useState } from 'react'
import { Button } from '@base-ui/react/button'
import { Dialog } from '@base-ui/react/dialog'
import tiwi from 'tiwi'
import { useTranslations } from '../../i18n'
import { CHAPTERS } from './chapters'

//
// Props.
//

interface ChapterMenuProps {
  readonly onTurn: (page: number) => void
}

//
// Style.
//

const Trigger = tiwi(Dialog.Trigger)`
  flex
  h-11
  items-center
  gap-2
  font-medium
  text-primary
  min-[60rem]:hidden
`

const Backdrop = tiwi(Dialog.Backdrop)`
  fixed
  inset-0
  z-50
  bg-scrim
`

const Drawer = tiwi(Dialog.Popup)`
  fixed
  inset-x-0
  bottom-0
  z-50
  mx-auto
  max-h-[90dvh]
  max-w-lg
  overflow-y-auto
  bg-[light-dark(#fcfbf9,#1a1a1d)]
  px-6
  pb-6
  text-primary
  shadow-dialog
`

const Header = tiwi.div`
  flex
  items-center
  justify-between
  py-3
`

const Title = tiwi(Dialog.Title)`
  text-xl
  font-semibold
  tracking-tight
`

const Close = tiwi(Dialog.Close)`
  min-h-11
  text-sm
`

const Item = tiwi(Button)`
  flex
  min-h-12
  w-full
  items-center
  justify-between
  border-t
  border-line-1
  text-start
  text-[15px]
`

const Number = tiwi.span`
  font-mono
  text-xs
  text-secondary
`

//
// Component.
//

export const ChapterMenu: FC<ChapterMenuProps> = props => {
  const { onTurn } = props
  const t = useTranslations()
  const [isOpen, setIsOpen] = useState(false)
  const jump = (page: number) => {
    setIsOpen(false)
    onTurn(page)
  }

  return (
    <Dialog.Root open={isOpen} onOpenChange={setIsOpen}>
      <Trigger>
        <svg width="15" height="15" viewBox="0 0 16 16" stroke="currentColor" aria-hidden="true">
          <path d="M1 3h2m2 0h10M1 8h2m2 0h10M1 13h2m2 0h10" />
        </svg>
        {t('guide.chapters')}
      </Trigger>
      <Dialog.Portal>
        <Backdrop />
        <Drawer>
          <Header>
            <Title>{t('guide.chapters')}</Title>
            <Close>{t('guide.dismiss')}</Close>
          </Header>
          <Item onClick={() => jump(1)}>{t('guide.cover')}</Item>
          <Item onClick={() => jump(3)}>{t('guide.contents')}</Item>
          {CHAPTERS.map(chapter => (
            <Item key={chapter.id} onClick={() => jump(chapter.page)}>
              {t(`guide.${chapter.id}.title`)}
              <Number>{chapter.page}</Number>
            </Item>
          ))}
        </Drawer>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
