import { createRouter } from '@tanstack/react-router'
import { routeTree } from './routeTree.gen'
import { productRewrite } from './products'

export function getRouter() {
  return createRouter({
    routeTree,
    rewrite: productRewrite,
    scrollRestoration: true,
  })
}

declare module '@tanstack/react-router' {
  interface Register {
    router: ReturnType<typeof getRouter>
  }
}
