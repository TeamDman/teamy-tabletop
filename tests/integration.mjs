import assert from 'node:assert/strict'
import { startDatabase } from '../scripts/host.mjs'
import { startSite } from '../scripts/site.mjs'
import { exerciseBrowser } from './browser-flow.mjs'
import { exerciseCli } from './cli.mjs'
import { privacy } from './privacy.mjs'
import { checkShapes } from './shapes.mjs'

checkShapes()
const db = await startDatabase(true)
let site
try {
  site = await startSite(db)
  await assert.rejects(startDatabase(true), { code: 'EADDRINUSE' })
  assert.ok((await fetch(db.origin + '/v1/ping')).ok)
  console.log('ok  A second launcher refused occupied ports and left the first database running')
  await privacy(db)
  const players = await exerciseCli(db)
  await exerciseBrowser(db, players)
} finally {
  site?.close()
  await db.stop()
}
