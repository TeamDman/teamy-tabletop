import { randomUUID } from 'node:crypto'
import { readFile, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { developmentFolder, startDatabase } from './host.mjs'
import { startSite } from './site.mjs'

// Stop through a local file owned by this launcher. No process name matching,
// remote admin endpoint, PID reuse or changes to the SpacetimeDB CLI config.
const session = join(developmentFolder(), 'local.session')
const request = join(developmentFolder(), 'local.request')
const read = async file => {
  try {
    return await readFile(file, 'utf8')
  } catch (error) {
    if (error.code !== 'ENOENT') throw error
    return ''
  }
}

async function stop() {
  const id = await read(session)
  if (!id) {
    console.log('No active local session.')
    return
  }
  await writeFile(request, id, { mode: 0o600 })
  const deadline = Date.now() + 15_000
  while (await read(session) === id) {
    if (Date.now() > deadline) throw new Error('Local launcher did not acknowledge shutdown')
    await delay(250)
  }
  console.log('Local session stopped.')
}

async function start() {
  const database = await startDatabase()
  const id = randomUUID()
  let site
  let timer
  try {
    site = await startSite(database)
    await writeFile(session, id, { mode: 0o600 })
    const shutdown = new Promise((resolve, reject) => {
      process.once('SIGINT', resolve)
      process.once('SIGTERM', resolve)
      timer = setInterval(() => {
        read(request).then(value => { if (value === id) resolve() }, reject)
      }, 1000)
    })
    console.log('Teamy Tabletop  ' + database.web + '\nSpacetimeDB     ' + database.db)
    console.log('Use Ctrl+C or node scripts/local.mjs stop to end this session.')
    await Promise.race([shutdown, database.ended.then(() => { throw new Error('Local database exited') })])
  } finally {
    clearInterval(timer)
    site?.close()
    await database.stop()
    if (await read(session) === id) await writeFile(session, '')
  }
}

if (process.argv.length === 2) await start()
else if (process.argv.length === 3 && process.argv[2] === 'stop') await stop()
else throw new Error('Usage: node scripts/local.mjs [stop]')
