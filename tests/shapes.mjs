import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { artifacts } from '../scripts/host.mjs'

// This runs before a database exists, without a profile or a bearer token.
export function checkShapes() {
  const { cli } = artifacts()
  function inspect(...args) {
    return execFileSync(cli, args, { windowsHide: true, encoding: 'utf8', timeout: 10_000 })
  }
  const commands = {
    Player: ['login', 'whoami'],
    Snapshot: ['show'],
    Selection: ['select'],
    Receipt: ['create', 'open-table', 'invite', 'join', 'dismiss', 'spawn', 'move', 'transform', 'rotate',
      'face', 'reveal', 'revoke', 'import-deck', 'draw', 'add-counter', 'set-counter', 'remove-counter', 'chat'],
  }
  for (const [shape, names] of Object.entries(commands)) {
    for (const name of names) {
      assert.ok(inspect(name, '--shape').startsWith(shape + ' (struct)'), name)
    }
  }
  assert.match(inspect('shape', 'show', 'TablePiece'), /shared_with/)
  assert.match(inspect('shape', 'show', 'TableMessage'), /seat_id/)
  console.log('ok  All 22 command result shapes and the message and object fields are discoverable offline')
}
