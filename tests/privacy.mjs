import assert from 'node:assert/strict'
import { eventually } from './browser.mjs'
import { absent, receiver } from './players.mjs'

const face = 'BLACKBERRY_71'
const hand = 'CANDLEWICK_39'
const top = 'CORIANDER_56'
const next = 'IRIS_99'
const chat = 'LANTERN_45'
const hidden = [face, hand, top, next, 'PRIVATE_903']
const privateTables = ['lobby', 'board', 'seat', 'presence', 'piece', 'chat_line']

async function checkTables(player) {
  for (const name of privateTables) {
    const query = 'SELECT * FROM ' + name
    const result = await player.sql(query)
    assert.equal(result.status, 400, name)
    assert.match(result.body, /may be marked private/)
    absent(result.body, ...hidden, chat)
    const socket = await player.subscribe(query)
    await socket.close()
    assert.equal(socket.frames.length, 1)
    assert.match(JSON.parse(socket.frames[0]).SubscriptionError.error, /may be marked private/)
    absent(socket.frames, ...hidden, chat)
  }
}

// Validate every message including deleted rows, before any application decoder runs.
// Wildcard subscribers must never receive an object, a chat line or procedure arguments.
function inspectFrames(frames, table) {
  let last
  for (const [index, frame] of frames.entries()) {
    absent(frame, ...hidden, chat)
    const msg = JSON.parse(frame)
    const change = index === 0 ? msg.InitialSubscription?.database_update : msg.TransactionUpdateLight?.update
    assert.ok(change, 'Expected only the initial snapshot and light table updates')
    for (const update of change.tables) {
      assert.equal(update.table_name, 'my_changes')
      for (const { deletes, inserts } of update.updates) {
        for (const row of [...deletes, ...inserts]) {
          const data = JSON.parse(row)
          assert.equal(data.length, 2)
          assert.equal(data[0], table)
          assert.ok(Number.isSafeInteger(data[1]) && data[1] >= 0)
        }
        if (deletes.length) last = undefined
        for (const row of inserts) last = JSON.parse(row)[1]
      }
    }
  }
  return last
}

async function sync(player, socket, table) {
  const rows = await player.revisions()
  assert.ok(rows.length <= 1)
  if (rows.length) assert.equal(rows[0][0], table)
  await eventually(() => inspectFrames(socket.frames, table) === rows[0]?.[1], 'live SQL revision on the wildcard socket')
}

async function checkAnonymous(database, outsider, table) {
  const read = async headers => fetch(database.db + '/call/observe', {
    method: 'POST', headers: { 'Content-Type': 'application/json', ...headers },
    body: '[]', redirect: 'error', signal: AbortSignal.timeout(10_000),
  })
  const unauthenticated = await read({})
  assert.equal(unauthenticated.status, 200)
  const snapshot = await unauthenticated.json()
  absent(snapshot, ...hidden, chat)
  assert.deepEqual(snapshot.slice(1), [[], [], [], []])
  const invalid = await read({ Authorization: 'Bearer invalid' })
  assert.equal(invalid.status, 401)
  absent(await invalid.text(), ...hidden, chat)
  const query = 'SELECT * FROM my_changes WHERE table_id = ' + table
  const result = await outsider.sql(query)
  assert.equal(result.status, 200)
  assert.deepEqual(JSON.parse(result.body)[0].rows, [])
  const filtered = await outsider.subscribe(query)
  await filtered.close()
  assert.equal(filtered.frames.length, 1)
  // SpacetimeDB may include the empty view descriptor when the outsider
  // has activity on a different table. No row may pass the explicit filter.
  for (const view of JSON.parse(filtered.frames[0]).InitialSubscription.database_update.tables) {
    assert.equal(view.table_name, 'my_changes')
    assert.equal(view.num_rows, 0)
    for (const update of view.updates) {
      assert.deepEqual(update.inserts, [])
      assert.deepEqual(update.deletes, [])
    }
  }
  absent([filtered.frames, result.body], ...hidden, chat)
  console.log('ok  No credentials returned an empty view, bad credentials failed and outsider filters returned no rows')
}

async function checkPresence(host, peer, seat) {
  const value = async () => (await host.observe())[2].find(row => row[0] === seat)[3]
  const revision = async () => (await host.revisions())[0][1]
  assert.equal(await value(), false)
  const start = await revision()
  const first = await peer.subscribe(undefined, true)
  let second
  try {
    await eventually(value, 'first active tab')
    assert.equal(await revision(), start + 1)
    second = await peer.subscribe(undefined, true)
    assert.equal(await revision(), start + 1)
    await first.close()
    assert.equal(await value(), true)
    assert.equal(await revision(), start + 1)
  } finally {
    await first.close()
    await second?.close()
  }
  await eventually(async () => !await value(), 'last tab closing')
  assert.equal(await revision(), start + 2)
  console.log('ok  Presence changed once for the first connection and once for the last disconnection')
}

export async function privacy(database) {
  // These are fresh players. None is the database publisher. The host is also
  // excluded from another player's private hand, face and deck order.
  const [host, owner, peer, outsider] = await Promise.all(Array.from({ length: 4 }, () => receiver(database)))
  assert.equal(new Set([host, owner, peer, outsider].map(p => p.identity)).size, 4)
  const table = await host.change('create', 'Session', 'Shared', 'Host')
  const other = await outsider.change('create', 'Elsewhere', 'Other', 'OtherHost')
  const ownerSeat = await host.change('invite', table, owner.identity, 'East')
  const peerSeat = await host.change('invite', table, peer.identity, 'West')
  const pending = await peer.observe()
  assert.equal(pending[1][0][7], false)
  assert.deepEqual(pending.slice(2), [[], [], []])
  await outsider.denied('join_table', table)
  await owner.denied('spawn', table, 'token', 'Outside', 100, 100, 'up')
  await owner.change('join_table', table)
  const card = await owner.change('spawn', table, 'card', face, 220, 380, 'down')
  const held = await owner.change('spawn', table, 'card', hand, 380, 380, 'hand')
  const deck = await owner.change('import_deck', table, 'Bundle', [top, next], 560, 380)
  await owner.change('chat', table, chat)
  await owner.denied('share', card, 1, 'West', peerSeat, true)
  await owner.denied('share', card, 1, 'OtherHost', (await outsider.observe())[1][0][5], true)
  await owner.denied('share', card, 1, 'East', ownerSeat, true)
  absent(await peer.observe(), ...hidden, chat)
  assert.deepEqual(await peer.revisions(), [[table, 0]])
  await peer.change('join_table', table)
  await peer.denied('join_table', table)
  await peer.denied('invite', table, outsider.identity, 'South')
  await peer.denied('dismiss', table, ownerSeat)
  await peer.denied('move_piece', card, 1, 400, 300)
  await peer.denied('set_face', card, 1, 'up')
  await peer.denied('draw', deck, 1)
  await peer.denied('share', held, 1, 'West', peerSeat, true)
  await outsider.denied('chat', table, 'Not here')
  await outsider.denied('set_face', card, 1, 'up')
  await checkAnonymous(database, outsider, table)
  await checkPresence(host, peer, peerSeat)
  const seats = [owner, peer, outsider]
  for (const player of seats) await checkTables(player)
  console.log('ok  18 private SQL reads and 18 matching subscriptions denied across two seats and an outsider')

  const watches = []
  const add = async (player, id) => {
    const socket = await player.subscribe()
    watches.push({ player, socket, id })
    await sync(player, socket, id)
    return socket
  }
  async function reconnect(player, id) {
    const index = watches.findLastIndex(w => w.player === player && w.id === id)
    assert.ok(index >= 0)
    const [{ socket }] = watches.splice(index, 1)
    await socket.close()
    inspectFrames(socket.frames, id)
    return add(player, id)
  }
  const flush = () => Promise.all(watches.map(w => sync(w.player, w.socket, w.id)))
  const piece = (snapshot, id) => snapshot[3].find(row => row[0] === id)
  const hiddenFrom = async player => {
    const snapshot = await player.observe()
    absent(snapshot, ...hidden)
    const back = piece(snapshot, card)
    assert.equal(back[3], 0)
    assert.equal(back[6], '')
    assert.equal(back[7], 'down')
    assert.equal(piece(snapshot, held), undefined)
    assert.equal(piece(snapshot, deck)[6], 'Bundle')
    assert.equal(snapshot[4][0][3], chat)
  }
  const unrelated = async () => {
    const snapshot = await outsider.observe()
    absent(snapshot, ...hidden, chat, 'Bundle', 'Session')
    assert.equal(snapshot[1].length, 1)
    assert.equal(snapshot[1][0][0], other)
    assert.equal(snapshot[3].length, 0)
  }
  try {
    const hostFeed = await add(host, table)
    const ownFeed = await add(owner, table)
    const peerFeed = await add(peer, table)
    const outsideFeed = await add(outsider, other)
    await hiddenFrom(peer)
    await hiddenFrom(host)
    await unrelated()
    const beforePrivate = await peer.observe()
    const beforeRevisions = await peer.revisions()
    const beforeHost = await host.revisions()
    await owner.change('spawn', table, 'card', 'PRIVATE_903', 390, 320, 'hand')
    await flush()
    assert.deepEqual(await peer.revisions(), beforeRevisions)
    assert.deepEqual(await host.revisions(), beforeHost)
    assert.deepEqual(await peer.observe(), beforePrivate)
    const original = await owner.observe()
    assert.equal(piece(original, card)[6], face)
    assert.equal(piece(original, held)[6], hand)
    absent(original, top, next)
    const drawn = await owner.change('draw', deck, 1)
    const afterDraw = await owner.observe()
    assert.equal(piece(afterDraw, drawn)[6], top)
    assert.equal(piece(afterDraw, drawn)[7], 'hand')
    absent(afterDraw, next)
    await owner.change('move_piece', card, 1, 430, 255)
    await flush()
    assert.deepEqual(piece(await peer.observe(), card)[4], [430, 255, 0])
    assert.equal(piece(await peer.observe(), deck)[9], 1)
    await hiddenFrom(peer)
    const beforeReveal = await host.observe()
    const beforeRevealRevisions = await host.revisions()
    const hostFrames = hostFeed.frames.length
    await owner.denied('share', card, 2, 'Host', peerSeat, true)
    await owner.change('share', card, 2, 'West', peerSeat, true)
    await owner.change('share', held, 1, 'West', peerSeat, true)
    await flush()
    const revealed = await peer.observe()
    assert.equal(piece(revealed, card)[6], face)
    assert.equal(piece(revealed, held)[6], hand)
    assert.deepEqual(piece(revealed, card)[10], [])
    assert.deepEqual(piece(await owner.observe(), card)[10], ['West'])
    absent(revealed, top, next)
    await hiddenFrom(host)
    await unrelated()
    await add(peer, table)
    assert.equal(piece(await peer.observe(), held)[6], hand)
    await owner.change('share', card, 3, 'West', peerSeat, false)
    await owner.change('share', held, 2, 'West', peerSeat, false)
    await flush()
    await hiddenFrom(peer)
    await reconnect(peer, table)
    await hiddenFrom(peer)
    await add(outsider, other)
    await unrelated()
    await owner.change('share', held, 3, 'West', peerSeat, true)
    await owner.change('set_face', held, 4, 'hand')
    await flush()
    await hiddenFrom(peer)
    await owner.change('share', card, 4, 'West', peerSeat, true)
    await flush()
    assert.deepEqual(await host.observe(), beforeReveal)
    assert.deepEqual(await host.revisions(), beforeRevealRevisions)
    assert.equal(hostFeed.frames.length, hostFrames)
    console.log('ok  Private hand additions and grants left other seats’ snapshots and revision streams unchanged')
    const token = await peer.change('spawn', table, 'token', 'Stone', 440, 590, 'up')
    await flush()
    assert.equal(piece(await peer.observe(), card)[6], face)
    assert.ok(piece(await owner.observe(), token))
    await host.change('dismiss', table, peerSeat)
    await flush()
    assert.deepEqual((await peer.observe()).slice(1), [[], [], [], []])
    assert.equal(piece(await owner.observe(), token), undefined)
    assert.deepEqual(piece(await owner.observe(), card)[10], [])
    await reconnect(peer, table)
    assert.deepEqual(await peer.revisions(), [])
    await peer.denied('move_piece', token, 1, 100, 100)
    const replacement = await host.change('invite', table, peer.identity, 'West')
    assert.notEqual(replacement, peerSeat)
    await peer.change('join_table', table)
    const current = piece(await owner.observe(), card)[3]
    assert.ok(current > 5, 'Removing an active grant advances the owner’s version')
    await owner.denied('share', card, current, 'West', peerSeat, true)
    await hiddenFrom(peer)
    await peer.denied('move_piece', token, 1, 100, 100)
    await outsider.change('chat', other, 'Outside barrier')
    await flush()
    await unrelated()
    assert.ok(ownFeed.frames.length > 10)
    assert.ok(peerFeed.frames.length > 10)
    assert.equal(outsideFeed.frames.length, 2, 'Only the outsider’s own barrier should be delivered')
    console.log('ok  Live wildcard data, inserts, deletes, SQL, snapshots, new connections, revocation and re-seating')
  } finally {
    await Promise.all(watches.map(w => w.socket.close()))
    for (const { socket, id } of watches) inspectFrames(socket.frames, id)
  }
}
