// A separate, loopback-only SpacetimeDB instance. Never use the CLI's default server or credentials.
import { execFileSync, spawn } from 'node:child_process'
import { once } from 'node:events'
import { mkdir, mkdtemp, readFile, writeFile } from 'node:fs/promises'
import { createServer } from 'node:net'
import { homedir, tmpdir } from 'node:os'
import { join } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'

const host = '127.0.0.1'
const version = '2.10.0'

export function endpoints(test) {
  const dbPort = test ? 6179 : 6177
  const webPort = test ? 6180 : 6178
  const name = test ? 'teamy-tabletop-test' : 'teamy-tabletop-dev'
  const origin = `http://${host}:${dbPort}`
  return { host, dbPort, webPort, origin, name, db: `${origin}/v1/database/${name}`, web: `http://${host}:${webPort}` }
}

export function artifacts() {
  const opts = { encoding: 'utf8', windowsHide: true }
  const args = ['metadata', '--offline', '--locked', '--format-version', '1', '--no-deps']
  const { target_directory: target } = JSON.parse(execFileSync('cargo', args, opts))
  return {
    wasm: join(target, 'wasm32-unknown-unknown', 'release', 'teamy_tabletop_server.wasm'),
    cli: join(target, 'debug', process.platform === 'win32' ? 'teamy-tabletop.exe' : 'teamy-tabletop'),
  }
}

async function checkFree(port) {
  const probe = createServer()
  probe.listen(port, host)
  await once(probe, 'listening')
  await new Promise(resolve => probe.close(resolve))
}

async function ownerToken(folder, origin, test) {
  const file = join(folder, 'publisher.token')
  if (!test) {
    try {
      return await readFile(file, 'utf8')
    } catch (error) {
      if (error.code !== 'ENOENT') throw error
    }
  }
  const result = await fetch(origin + '/v1/identity', { method: 'POST', redirect: 'error' })
  if (!result.ok) throw new Error('Could not create a local publisher identity')
  const { token } = await result.json()
  if (!test) await writeFile(file, token, { mode: 0o600, flag: 'wx' })
  return token
}

export function developmentFolder() {
  return join(process.env.LOCALAPPDATA ?? join(homedir(), '.local', 'share'), 'teamy-tabletop', 'development')
}

export async function startDatabase(test = false) {
  const config = endpoints(test)
  const { origin, db, dbPort, webPort } = config
  const binary = process.env.SPACETIMEDB_STANDALONE ?? (process.platform === 'win32'
    ? join(process.env.LOCALAPPDATA, 'SpacetimeDB', 'bin', version, 'spacetimedb-standalone.exe')
    : 'spacetimedb-standalone')
  const installed = execFileSync(binary, ['--version'], { encoding: 'utf8', windowsHide: true })
  if (!installed.includes('tool version ' + version + ';')) throw new Error('Requires standalone ' + version)
  const wasm = await readFile(artifacts().wasm)
  await checkFree(dbPort)
  await checkFree(webPort)
  const folder = test ? await mkdtemp(join(tmpdir(), 'teamy-tabletop-test-'))
    : developmentFolder()
  await mkdir(folder, { recursive: true, mode: 0o700 })
  const args = ['start', '--listen-addr', `${host}:${dbPort}`, '--non-interactive',
    '--data-dir', join(folder, 'data'), '--jwt-pub-key-path', join(folder, 'public.pem'),
    '--jwt-priv-key-path', join(folder, 'private.pem'), '--page_pool_max_size', '134217728']
  if (test) args.push('--in-memory')
  const child = spawn(binary, args, {
    windowsHide: true, stdio: ['ignore', 'ignore', 'pipe'],
    env: { ...process.env, RAYON_NUM_THREADS: '2', TOKIO_WORKER_THREADS: '2', RUST_LOG: 'error' },
  })
  let startupError = ''
  const onError = chunk => { startupError = (startupError + chunk).slice(-2048) }
  child.stderr.on('data', onError)
  const ended = once(child, 'exit')
  async function stop() {
    if (child.exitCode == null && child.signalCode == null) child.kill()
    await ended
  }
  try {
    const deadline = Date.now() + 30_000
    while (true) {
      if (child.exitCode != null || child.signalCode != null || Date.now() > deadline) {
        throw new Error('Local database failed to start. ' + startupError)
      }
      try {
        const ping = await fetch(origin + '/v1/ping', { redirect: 'error', signal: AbortSignal.timeout(1000) })
        if (ping.ok) break
      } catch (error) {
        if (error.cause?.code !== 'ECONNREFUSED' && error.name !== 'TimeoutError') throw error
      }
      await delay(150)
    }
    child.stderr.off('data', onError)
    child.stderr.resume()
    const owner = await ownerToken(folder, origin, test)
    const publish = await fetch(db, {
      method: 'PUT', redirect: 'error', body: wasm,
      headers: { Authorization: 'Bearer ' + owner, 'Content-Type': 'application/octet-stream' },
    })
    if (!publish.ok) throw new Error(`Local module publication failed (${publish.status}): ${await publish.text()}`)
    return { ...config, folder, stop, ended }
  } catch (error) {
    await stop()
    throw error
  }
}
