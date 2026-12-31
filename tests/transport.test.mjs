import assert from 'node:assert/strict'
import test from 'node:test'
import { setImmediate as tick } from 'node:timers/promises'
import { TableConnection } from '../web/transport.mjs'

// Deterministic ordering here complements the real database and browser tests.
// Each test file runs in its own Node test process.
function stub(t, name, value) {
  const saved = Object.getOwnPropertyDescriptor(globalThis, name)
  Object.defineProperty(globalThis, name, { configurable: true, value })
  t.after(() => {
    if (saved) Object.defineProperty(globalThis, name, saved)
    else delete globalThis[name]
  })
}

function fixture(t, expired = false) {
  const reads = []
  const sockets = []
  const states = []
  const status = []
  stub(t, 'sessionStorage', { getItem: () => 'fixture' })
  stub(t, 'WebSocket', class {
    static OPEN = 1
    readyState = 1
    constructor() { sockets.push(this) }
    send() {}
    close() { this.readyState = 3 }
    emit(type) { this.onmessage({ data: JSON.stringify({ [type]: {} }) }) }
  })
  stub(t, 'fetch', async (url, { signal }) => {
    if (expired) return new Response('', { status: 401 })
    if (url.endsWith('/websocket-token')) return Response.json({ token: 'ticket' })
    if (url.endsWith('/move_piece')) return Response.json([7, ''])
    assert.ok(url.endsWith('/observe'))
    const { resolve, promise } = Promise.withResolvers()
    reads.push({ finish: id => resolve(Response.json([id, [], [], [], []])), signal })
    return promise
  })
  const connection = new TableConnection('http://127.0.0.1:6178',
    (value, hint) => status.push([value, hint]),
    state => states.push(state?.identity ?? null))
  t.after(() => connection.disconnect())
  return { connection, reads, sockets, states, status }
}

test('a burst of notices cannot starve an acknowledged edit or publish a disconnected snapshot', async t => {
  const { connection, reads, sockets, states, status } = fixture(t)
  await connection.connect()
  const [socket] = sockets
  socket.emit('IdentityToken')
  await assert.rejects(connection.mutate('move_piece', [7, 1, 500, 300]), /reconnect/)
  socket.emit('InitialSubscription')
  await tick()
  assert.equal(reads.length, 1)
  reads[0].finish('initial')
  await tick()
  assert.equal(status.at(-1)[0], 'live')
  const burst = () => {
    for (let i = 0; i < 30; i++) socket.emit('TransactionUpdateLight')
  }
  burst()
  await tick()
  assert.equal(reads.length, 2)
  const write = connection.mutate('move_piece', [7, 1, 500, 300])
  await tick()
  reads[1].finish('before')
  await tick()
  assert.equal(reads.length, 3)
  burst()
  reads[2].finish('committed')
  await tick()
  assert.equal(reads.length, 4)
  assert.equal(await write, 7)
  assert.deepEqual(states, [null, 'initial', 'before', 'committed'])
  connection.disconnect()
  assert.equal(reads[3].signal.aborted, true)
  reads[3].finish('old')
  socket.emit('TransactionUpdateLight')
  await tick()
  assert.equal(states.at(-1), null)
  assert.equal(reads.length, 4)
})

test('a rejected browser session stays offline with an actionable status', async t => {
  const { connection, reads, sockets, states, status } = fixture(t, true)
  await connection.connect()
  assert.equal(status.at(-1)[0], 'offline')
  assert.match(status.at(-1)[1], /rejected this session/)
  assert.equal(states.at(-1), null)
  assert.deepEqual(sockets, [])
  assert.deepEqual(reads, [])
})
