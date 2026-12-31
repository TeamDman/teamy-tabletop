import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { artifacts } from '../scripts/host.mjs'
import { eventually } from './browser.mjs'

async function identity(origin) {
  const issued = await fetch(origin + '/v1/identity', { method: 'POST', redirect: 'error' })
  assert.equal(issued.status, 200)
  const player = await issued.json()
  assert.match(player.identity, /^[\da-f]{64}$/i)
  assert.ok(player.token)
  return player
}

export async function cliPlayer(database, name) {
  const { cli } = artifacts()
  const env = { ...process.env, TEAMY_TABLETOP_HOME_DIR: database.folder }
  const windows = process.platform === 'win32'
  if (!windows) {
    env['TEAMY_TABLETOP_TEST_' + name.toUpperCase()] = (await identity(database.origin)).token
  }
  function run(args, denied) {
    const result = spawnSync(cli, ['--test-server', '--profile', name, ...args.map(String)], {
      encoding: 'utf8', windowsHide: true, env, timeout: 20_000,
    })
    if (result.error) throw result.error
    const reason = name + ' ' + args[0]
    // Fail without printing command arguments, credentials or the response body.
    assert.ok(Number.isInteger(result.status), reason)
    assert.ok(!/Bearer |eyJ[\w-]+\.[\w-]+\./.test(result.stdout + result.stderr), 'Sensitive output from ' + reason)
    if (denied) {
      assert.notEqual(result.status, 0, reason + ' should have failed')
      if (denied instanceof RegExp) assert.match(result.stderr, denied, reason)
      return
    }
    assert.equal(result.status, 0, reason + ' should have succeeded')
    return JSON.parse(result.stdout)
  }
  const call = (...args) => run(args)
  const reject = (expected, ...args) => run(args, expected)
  if (windows) reject(/login first/, 'whoami')
  const logged = call('login')
  assert.equal(logged.profile, name)
  assert.match(logged.identity, /^[\da-f]{64}$/i)
  if (windows) reject(/already exists/, 'login')
  assert.deepEqual(call('whoami'), logged)
  return {
    identity: logged.identity, call, reject, show: () => call('show'),
    change: (...args) => {
      const receipt = call(...args)
      assert.ok(receipt.id > 0, args[0])
      return receipt.id
    },
  }
}

// Independent of both application clients. Retain received frames, never the auth handshake.
export async function receiver({ origin, db }) {
  const issued = await identity(origin)
  const headers = { Authorization: 'Bearer ' + issued.token, 'Content-Type': 'application/json' }
  async function post(url, body) {
    const response = await fetch(url, {
      method: 'POST', headers, body, redirect: 'error', signal: AbortSignal.timeout(10_000),
    })
    return { status: response.status, body: await response.text() }
  }
  async function call(procedure, ...args) {
    const result = await post(db + '/call/' + procedure, JSON.stringify(args))
    assert.equal(result.status, 200, procedure)
    return JSON.parse(result.body)
  }
  async function change(procedure, ...args) {
    const [id, reason] = await call(procedure, ...args)
    assert.equal(reason, '', procedure)
    assert.ok(id > 0, procedure)
    return id
  }
  async function denied(procedure, ...args) {
    const [id, reason] = await call(procedure, ...args)
    assert.equal(id, 0, procedure)
    assert.ok(reason, procedure)
  }
  async function observe() {
    const snapshot = await call('observe')
    assert.ok(snapshot[0] === issued.identity, 'Projection must belong to the authenticated player')
    return snapshot
  }
  const sql = query => post(db + '/sql', query)
  async function revisions() {
    const result = await sql('SELECT * FROM my_changes')
    assert.equal(result.status, 200)
    return JSON.parse(result.body)[0].rows
  }
  async function subscribe(query = 'SELECT * FROM *', mark = false) {
    const ticket = await post(origin + '/v1/identity/websocket-token')
    assert.equal(ticket.status, 200)
    const url = new URL(db + '/subscribe')
    url.protocol = 'ws:'
    url.searchParams.set('token', JSON.parse(ticket.body).token)
    const socket = new WebSocket(url, 'v1.json.spacetimedb')
    const frames = []
    let failed = false
    const closed = new Promise(resolve => { socket.onclose = resolve })
    socket.onerror = () => { failed = true }
    socket.onmessage = event => {
      if (JSON.parse(event.data).IdentityToken) {
        if (mark) socket.send(JSON.stringify({ CallReducer: { reducer: 'mark_present', args: '[]', request_id: 0, flags: 1 } }))
        socket.send(JSON.stringify({ Subscribe: { query_strings: [query], request_id: 1 } }))
      } else frames.push(event.data)
    }
    async function close() {
      socket.close()
      await closed
    }
    try {
      await eventually(() => {
        assert.ok(!failed, 'Subscription socket failed')
        return frames.length
      }, 'first subscription response')
      return { frames, close }
    } catch (error) {
      await close()
      throw error
    }
  }
  return { identity: issued.identity, call, change, denied, observe, sql, revisions, subscribe }
}

export function absent(received, ...markers) {
  const raw = typeof received === 'string' ? received : JSON.stringify(received)
  for (const marker of markers) assert.ok(!raw.includes(marker), 'Received forbidden fixture marker ' + marker)
}
