import { useLayoutEffect, useRef } from 'react'

// Keep keyboard focus in a scene only when its focused control was just removed.
export function useSceneFocus() {
  const scene = useRef<HTMLDivElement>(null)
  const previous = useRef<HTMLElement | undefined>(undefined)

  useLayoutEffect(() => {
    const container = scene.current
    const remember = (event: FocusEvent) => {
      const target = event.target
      previous.current = target instanceof HTMLElement && container?.contains(target) ? target : undefined
    }
    document.addEventListener('focusin', remember)
    return () => document.removeEventListener('focusin', remember)
  }, [])

  useLayoutEffect(() => {
    if (previous.current && !previous.current.isConnected && document.activeElement === document.body) {
      const container = scene.current
      const control = container?.querySelector<HTMLElement>('[data-replay], [data-default="true"]:enabled')
        ?? container?.querySelector<HTMLElement>('input:not([type=hidden], [type=radio]), button:enabled, [role=radio][tabindex="0"]')
      control?.focus({ preventScroll: true })
    }
  })

  return scene
}
