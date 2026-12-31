import assert from 'node:assert/strict'
import { writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { absent, cliPlayer } from './players.mjs'

export const ref = (piece, version) => ['--piece', piece, '--version', version]
export const at = (x, y) => ['--x', x, '--y', y]
export const lookup = (player, id) => player.show().pieces.find(piece => piece.id === id)

export async function exerciseCli(db) {
  const blue = await cliPlayer(db, 'blue')
  const red = await cliPlayer(db, 'red')
  assert.ok(blue.identity !== red.identity)
  red.reject(true, 'show', '--actor', blue.identity)
  const table = blue.change('create', '--lobby', 'Atrium', '--name', 'Table one', '--seat', 'North')
  const here = ['--table', table]
  const [{ lobby_id: lobby, seat_id: host }] = blue.show().tables
  const side = blue.change('open-table', '--lobby-id', lobby, '--name', 'Side table', '--seat', 'Host')
  const offTable = blue.change('spawn', '--table', side, '--kind', 'token', '--title', 'SIDE_ROOM', '--side', 'up', ...at(320, 320))
  red.reject(/invitation required/, 'join', ...here)
  red.reject(/lobby owner required/, 'open-table', '--lobby-id', lobby, '--name', 'Other', '--seat', 'South')
  const invite = ['invite', ...here, '--guest', red.identity, '--seat', 'South']
  const guest = blue.change(...invite)
  blue.reject(/already in use/, ...invite)
  blue.reject(/seat unavailable/, 'dismiss', ...here, '--seat-id', host)
  red.reject(/active seat required/, 'chat', ...here, '--text', 'Too soon')
  assert.equal(red.show().tables[0].active, false)
  assert.equal(red.change('join', ...here), guest)
  red.reject(/host seat required/, 'dismiss', ...here, '--seat-id', host)
  red.reject(/active seat required/, 'select', '--table', side, '--left', 0, '--right', 800, '--top', 0, '--bottom', 600)
  assert.equal(red.show().tables.length, 1)
  absent(red.show(), 'SIDE_ROOM')
  console.log('ok  Two authenticated CLI profiles, protected invitations, lobby isolation and host permissions')

  const secret = 'CITRUS_54'
  const card = blue.change('spawn', ...here, '--kind', 'card', '--side', 'down', '--title', secret, ...at(300, 300))
  const token = blue.change('spawn', ...here, '--kind', 'token', '--side', 'up', '--title', 'Leaf', ...at(500, 300))
  const other = red.change('spawn', ...here, '--kind', 'token', '--side', 'up', '--title', 'Ring', ...at(400, 450))
  const counter = blue.change('add-counter', ...ref(card, 1), '--value', 2)
  assert.equal(lookup(red, counter).parent, card)
  assert.equal(lookup(red, card).title, '')
  assert.equal(lookup(red, card).version, 0)
  absent(red.show(), secret)
  red.reject(/object unavailable/, 'move', ...ref(card, 1), ...at(350, 500))
  red.reject(/object unavailable/, 'set-counter', ...ref(counter, 1), '--value', 55)
  const group = blue.call('select', ...here, '--left', 600, '--top', 600, '--right', 100, '--bottom', 100)
  assert.equal(group.selection, card + '@1,' + token + '@1')
  const before = blue.show().pieces
  const invalid = (query, reason, dx = 1) => blue.reject(reason, 'transform', '--selection', query, '--dx', dx, '--dy', 0, '--turns', 0)
  invalid(card + '@1,' + other + '@1', /object unavailable/)
  invalid(card + '@1,' + token + '@2', /stale object/)
  invalid(card + '@1,' + offTable + '@1', /one table/)
  invalid(card + '@1,' + card + '@1', /duplicate/)
  // The first write is valid. The second falls off the board and rolls back both.
  invalid(group.selection, /keep centres/, 700)
  assert.deepEqual(blue.show().pieces, before)
  blue.change('rotate', '--selection', group.selection, '--turns=-1')
  const pose = id => {
    const { x, y, turns } = lookup(red, id)
    return [x, y, turns]
  }
  assert.deepEqual(pose(card), [400, 400, 3])
  assert.deepEqual(pose(token), [400, 200, 3])
  assert.deepEqual(pose(counter), pose(card))
  invalid(group.selection, /stale object/)
  blue.change('transform', '--selection', card + '@2,' + token + '@2', '--dx', 15, '--dy=-5', '--turns', 1)
  assert.deepEqual(pose(card), [315, 295, 0])
  assert.deepEqual(pose(token), [515, 295, 0])
  blue.change('move', ...ref(card, 3), ...at(710, 480))
  assert.deepEqual(pose(counter), [710, 480, 0])
  blue.change('set-counter', ...ref(counter, 1), '--value=-7')
  assert.equal(lookup(red, counter).value, -7)
  const viewer = ['--seat', 'South', '--seat-id', guest]
  blue.change('reveal', ...ref(card, 4), ...viewer)
  assert.equal(lookup(red, card).title, secret)
  blue.change('revoke', ...ref(card, 5), ...viewer)
  absent(red.show(), secret)
  blue.change('face', ...ref(card, 6), '--side', 'hand')
  assert.equal(lookup(red, card), undefined)
  assert.equal(lookup(red, counter), undefined)
  blue.reject(/play the card/, 'set-counter', ...ref(counter, 2), '--value', 22)
  blue.reject(/play the card/, 'remove-counter', ...ref(counter, 2))
  blue.reject(/play the card/, 'move', ...ref(card, 7), ...at(220, 300))
  blue.change('face', ...ref(card, 7), '--side', 'up')
  assert.equal(lookup(red, card).title, secret)
  assert.equal(lookup(red, counter).value, -7)
  blue.change('remove-counter', ...ref(counter, 2))
  assert.equal(lookup(red, counter), undefined)
  console.log('ok  CLI selection, rotation, atomic rollback, movement, counters, private reveals and hand transitions')

  const file = join(db.folder, 'fixture.txt')
  const titles = ['MORNING_11', 'TWILIGHT_19']
  await writeFile(file, '\uFEFF' + titles[0] + '\r\n\r\n  ' + titles[1] + ' \n', { flag: 'wx' })
  const deck = blue.change('import-deck', ...here, '--title', 'Seasons', '--file', file, ...at(240, 320))
  absent(blue.show(), ...titles)
  red.reject(/object unavailable/, 'draw', ...ref(deck, 1))
  for (const [index, title] of titles.entries()) {
    const id = blue.change('draw', ...ref(deck, index + 1))
    const drawn = lookup(blue, id)
    assert.equal(drawn.title, title)
    assert.equal(drawn.side, 'hand')
    assert.equal(lookup(red, deck).value, titles.length - index - 1)
    absent(red.show(), ...titles)
  }
  blue.reject(/empty deck/, 'draw', ...ref(deck, 3))
  red.change('chat', ...here, '--text', 'Ready to play')
  assert.equal(blue.show().messages.at(-1).author, 'South')
  assert.equal(blue.show().messages.at(-1).seat_id, guest)
  blue.change('dismiss', ...here, '--seat-id', guest)
  assert.deepEqual(red.show().tables, [])
  assert.deepEqual(red.show().messages, [])
  red.reject(/object unavailable/, 'move', ...ref(other, 1), ...at(300, 600))
  console.log('ok  CLI ordered UTF-8 import, hidden draws, chat attribution and dismissal')
  return { blue, red, lobby }
}
