import type { FC, ReactNode } from 'react'
import { Button as BaseButton } from '@base-ui/react/button'
import tiwi from 'tiwi'

//
// Props.
//

interface ButtonProps {
  readonly intent?: 'primary' | 'secondary' | 'ghost'
  readonly size?: 'small' | 'regular' | 'large'
  readonly type?: 'button' | 'submit' | 'reset'
  readonly isDisabled?: boolean
  readonly isFullWidth?: boolean
  readonly ariaLabel?: string
  readonly children: ReactNode
  readonly onClick?: () => void
}

//
// Style.
//

const StyledButton = tiwi(BaseButton)`
  inline-flex
  items-center
  justify-center
  gap-2
  rounded-lg
  font-medium
  transition-colors

  focus-visible:outline-none
  focus-visible:ring-2
  focus-visible:ring-focus-ring

  disabled:pointer-events-none
  disabled:opacity-disabled

  ${{
    $defaultVariants: {
      intent: 'secondary',
      size: 'regular',
    },
    intent: {
      primary: `
        bg-inverse
        text-on-inverse
        hover:opacity-85
        active:opacity-75
      `,
      secondary: `
        border
        border-line-1
        bg-surface-2
        text-primary
        hover:bg-fill-2
        active:bg-fill-3
      `,
      ghost: `
        text-secondary
        hover:bg-fill-1
        hover:text-primary
        active:bg-fill-2
      `,
    },
    size: {
      small: `
        min-h-8
        px-2.5
        py-1
        text-xs
      `,
      regular: `
        min-h-10
        px-3.5
        py-2
        text-sm
      `,
      large: `
        min-h-11
        px-5
        py-2.5
        text-sm
      `,
    },
    fullWidth: `
      w-full
    `,
  }}
`

//
// Component.
//

export const Button: FC<ButtonProps> = props => {
  const {
    intent,
    size,
    type = 'button',
    isDisabled,
    isFullWidth,
    ariaLabel,
    children,
    onClick,
  } = props

  return (
    <StyledButton
      type={type}
      disabled={isDisabled}
      aria-label={ariaLabel}
      $intent={intent}
      $size={size}
      $fullWidth={isFullWidth}
      onClick={onClick}
    >
      {children}
    </StyledButton>
  )
}
