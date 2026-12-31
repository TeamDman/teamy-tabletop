import test from 'node:test'
import assert from 'node:assert/strict'
import { decode, pointAt, boxSelection, boundedShift, parseDeck, handles } from '../web/geometry.mjs'
import { TableConnection } from '../web/transport.mjs'

const wire = ['synthetic', [[7, 1, 'Club', 'North', true, 2, 'Red', true]], [[2, 7, 'Red', true, true]], [
  [1, 7, 2, 4, [150, 200, 0], 'card', 'Copper', 'up', 0, 0, []],
  [2, 7, 2, 5, [850, 300, 1], 'token', 'Stone', 'up', 0, 0, []],
  [3, 7, 2, 1, [150, 200, 0], 'card', 'Private', 'hand', 0, 0, []],
  [4, 7, 3, 0, [300, 200, 2], 'card', '', 'down', 0, 0, []],
  [5, 7, 2, 1, [150, 200, 0], 'counter', '', 'up', 1, 9, []],
], [[1, 7, 'Red', 'Hello', 2]]]
const state = decode(wire)

test('map client pixels to the same logical centres at different screen sizes', () => {
  assert.deepEqual(pointAt({ left: 10, top: 30, width: 600, height: 380 }, 310, 220), { x: 600, y: 380 })
  assert.deepEqual(pointAt({ left: 20, top: 60, width: 1200, height: 760 }, 620, 440), { x: 600, y: 380 })
})

test('box selection preserves revisions and excludes other seats, hands and attachments', () => {
  const group = boxSelection(state.pieces, 2, { x: 850, y: 300 }, { x: 150, y: 200 })
  assert.deepEqual(handles(group), [[1, 4], [2, 5]])
  assert.deepEqual(boundedShift(group, -999, 700), { dx: -70, dy: 380 })
  assert.deepEqual(boundedShift(group, 999, -700), { dx: 270, dy: -120 })
  assert.equal(state.pieces[3].title, '')
  assert.equal(state.messages[0].text, 'Hello')
  assert.equal(state.messages[0].seatId, 2)
})

test('text import preserves order, repeated names and literal punctuation', () => {
  assert.deepEqual(parseDeck('\ufeffMaple\r\n\n Maple \nGold & Ink'), ['Maple', 'Maple', 'Gold & Ink'])
})

test('no caller-selected remote endpoint', () => {
  assert.throws(() => new TableConnection('https://example.org'), /local/)
})
