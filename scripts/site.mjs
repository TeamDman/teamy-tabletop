import { once } from 'node:events'
import { readFile } from 'node:fs/promises'
import { createServer } from 'node:http'

const files = new Map([
  ['/', ['index.html', 'text/html']],
  ['/style.css', ['style.css', 'text/css']],
  ['/art.svg', ['art.svg', 'image/svg+xml']],
  ...['app', 'transport', 'geometry', 'render'].map(name => ['/' + name + '.mjs', [name + '.mjs', 'text/javascript']]),
])

export async function startSite({ host, webPort, origin }) {
  const site = createServer(async (req, res) => {
    const file = files.get(req.url)
    if (req.method !== 'GET' || req.headers.host !== `${host}:${webPort}` || !file) {
      res.writeHead(404).end()
      return
    }
    const [name, type] = file
    try {
      const data = await readFile(new URL('../web/' + name, import.meta.url))
      res.writeHead(200, {
        'Content-Type': type + '; charset=utf-8',
        'Cache-Control': 'no-store',
        'Referrer-Policy': 'no-referrer',
        'X-Content-Type-Options': 'nosniff',
        'Permissions-Policy': 'camera=(), microphone=(), geolocation=()',
        'Content-Security-Policy': `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src ${origin} ${origin.replace('http:', 'ws:')}; frame-ancestors 'none'; base-uri 'none'; form-action 'none'`,
      }).end(data)
    } catch {
      res.writeHead(500).end('Local web file unavailable')
    }
  })
  site.listen(webPort, host)
  await once(site, 'listening')
  return site
}
