import { createFileRoute } from '@tanstack/react-router'
import { BRAND } from '../../brand'

export const Route = createFileRoute('/api/health')({
  server: {
    handlers: {
      GET: async () => {
        return Response.json(
          {
            status: 'ok',
            service: BRAND.workerName,
            runtime: 'cloudflare-workers',
          },
          {
            headers: {
              'cache-control': 'no-store',
            },
          },
        )
      },
    },
  },
})
