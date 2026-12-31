import { boundedShift, boxSelection, handles, parseDeck, pointAt } from './geometry.mjs'
import { byId, clearPrivateState, field, inspect, objects, room } from './render.mjs'
import { TableConnection } from './transport.mjs'

const board = byId('board')
const modal = byId('modal')
const editor = byId('editor')
let state
let table
let items = []
let selected = new Set()
let drag
let busy = false
let submit
let noticeTimer

function notice(error) {
  clearTimeout(noticeTimer)
  byId('notice').textContent = error.message ?? String(error)
  byId('notice').hidden = false
  noticeTimer = setTimeout(() => { byId('notice').hidden = true }, 8000)
}

function status(value, hint = '') {
  byId('connection-hint').textContent = hint
  byId('connection').dataset.status = value
  byId('connection').textContent = { connecting: 'Connecting', live: 'Live', offline: 'Offline' }[value]
  byId('waiting').querySelector('h1').textContent = value === 'offline'
    ? 'Local table offline.' : 'Connecting to the table…'
}

function chosen() {
  return items.filter(piece => selected.has(piece.id))
}

function choose(next) {
  selected = new Set(next.map(item => item.id))
  for (const button of document.querySelectorAll('[data-piece]')) {
    const active = selected.has(Number(button.dataset.piece))
    button.classList.toggle('selected', active)
    button.setAttribute('aria-pressed', String(active))
  }
  if (table) inspect(chosen(), table, state.seats)
}

const preferredKey = 'tabletop:active'
function present(next, preferred = table?.id ?? Number(sessionStorage.getItem(preferredKey))) {
  state = next
  const active = next?.tables.filter(entry => entry.active) ?? []
  const current = active.find(entry => entry.id === preferred) ?? active[0]
  if (!next || current?.id !== table?.id) {
    clearPrivateState()
    selected.clear()
    cancelDrag()
  }
  table = current
  if (current) sessionStorage.setItem(preferredKey, String(current.id))
  items = next?.pieces.filter(piece => piece.table === table?.id) ?? []
  if (!next) return
  room(state, table)
  if (!table) return
  selected = new Set(chosen().map(item => item.id))
  objects(items, table, selected)
  inspect(chosen(), table, state.seats)
}

const connection = new TableConnection(location.origin, status, present)

async function change(name, args) {
  if (busy) throw new Error('A change is still in progress')
  busy = true
  byId('notice').hidden = true
  try {
    const id = await connection.mutate(name, args)
    if (['create', 'open_table', 'join_table'].includes(name)) {
      present(state, name === 'join_table' ? args[0] : id)
    } else if (['spawn', 'add_counter', 'import_deck', 'draw'].includes(name)) {
      choose(items.filter(p => p.id === id))
    }
    return id
  } catch (error) {
    if (state) connection.refresh().catch(() => connection.connect())
    throw error
  } finally {
    busy = false
  }
}

function dialog(title, fields, confirm, action) {
  byId('modal-title').textContent = title
  byId('fields').replaceChildren(...fields)
  byId('form-error').hidden = true
  byId('confirm').textContent = confirm
  submit = action
  modal.showModal()
  const first = byId('fields').querySelector('input,textarea,select')
  first?.focus()
  first?.select?.()
}

function description(text) {
  const detail = document.createElement('p')
  detail.textContent = text
  return detail
}

modal.addEventListener('close', () => {
  // The close event is queued. Don't erase a dialog that opened in the meantime.
  if (modal.open) return
  submit = null
  byId('fields').replaceChildren()
  byId('form-error').textContent = ''
})

editor.addEventListener('submit', async event => {
  event.preventDefault()
  byId('confirm').disabled = true
  try {
    await submit(Object.fromEntries(new FormData(editor)))
    modal.close()
  } catch (error) {
    if (modal.open) {
      byId('form-error').textContent = error.message
      byId('form-error').hidden = false
    } else notice(error)
  } finally {
    byId('confirm').disabled = false
  }
})

function newTable() {
  const lobbies = new Map(state.tables.filter(t => t.host).map(t => [t.lobbyId, t.lobby]))
  const name = field('lobby', 'Lobby name', 'The Lantern Room')
  const fields = [name, field('name', 'Table name', 'Open play'), field('seat', 'Your seat name', 'South')]
  if (lobbies.size) {
    const pick = field('existing', 'Lobby', table?.lobbyId, 'select', [...lobbies, ['', 'New lobby']])
    pick.lastChild.required = false
    const update = () => {
      name.hidden = !!pick.lastChild.value
      name.lastChild.disabled = name.hidden
    }
    pick.addEventListener('change', update)
    update()
    fields.unshift(pick)
  }
  fields.push(description('This seat lasts for this browser session. To keep a host identity between sessions, start the table with a CLI profile.'))
  dialog('Start a table', fields, 'Start table', data => data.existing
    ? change('open_table', [Number(data.existing), data.name, data.seat])
    : change('create', [data.lobby, data.name, data.seat]))
}

function newObject(kind) {
  const { id } = table
  const titles = { token: 'Add a token', card: 'Add a card', deck: 'Import a deck' }
  const fields = [field('title', { card: 'Card title', deck: 'Public deck name', token: 'Token label' }[kind])]
  if (kind === 'card') {
    fields.push(field('side', 'Visibility', 'up', 'select', [['up', 'Face up'], ['down', 'Face down'], ['hand', 'My hand']]))
  }
  if (kind === 'deck') {
    fields.push(field('cards', 'One card per line, top card first', '', 'textarea'))
  }
  // Pick an unoccupied centre. The server validates the submitted position.
  const roots = items.filter(p => !p.parent && p.side !== 'hand')
  const slots = [380, 220, 540, 80, 680].flatMap(y =>
    [600, 458, 742, 316, 884, 174, 1026].map(x => [x, y]))
  const [x, y] = slots.find(([x, y]) => !roots.some(p => Math.abs(p.x - x) < 115 && Math.abs(p.y - y) < 146)) ?? [600, 380]
  dialog(titles[kind], fields, kind === 'deck' ? 'Import deck' : 'Add to table', data => kind === 'deck'
    ? change('import_deck', [id, data.title, parseDeck(data.cards), x, y])
    : change('spawn', [id, kind, data.title, x, y, data.side ?? 'up']))
}

function selectViewer(piece, grant) {
  const recipients = state.seats.filter(s => s.table === table.id && s.active && s.id !== table.seatId
    && piece.sharedWith.includes(s.name) !== grant)
  const options = recipients.map(s => [s.id, s.name + ' · #' + s.id])
  if (!options.length) throw new Error(grant ? 'No other eligible seats. Invite another player first.' : 'No active reveals.')
  dialog(grant ? 'Private reveal' : 'End private reveal',
    [field('seat', 'Seat', options[0][0], 'select', options)],
    grant ? 'Reveal to seat' : 'Revoke access',
    data => {
      const recipient = recipients.find(s => s.id === Number(data.seat))
      return change('share', [piece.id, piece.version, recipient.name, recipient.id, grant])
    })
}

function actionable(group) {
  return group.length && group.every(p => p.owner === table.seatId && p.side !== 'hand' && !p.parent)
}

function transform(group, dx, dy, turns) {
  if (actionable(group)) return change('transform', [handles(group), dx, dy, turns])
}

async function dispatch(button) {
  const action = button.dataset.action
  if (action === 'retry') return connection.connect()
  if (action === 'close') return modal.close()
  if (!state) return
  if (action === 'identity') {
    const identity = field('identity', 'My public player ID', state.identity, 'textarea')
    identity.lastChild.readOnly = true
    return dialog('Invite this player', [description('Share this public ID with the host. Reloads keep your seat. Closing this tab ends this browser session.'), identity],
      'Copy player ID', () => navigator.clipboard.writeText(state.identity))
  }
  if (action === 'new') return newTable()
  if (action === 'join') return change('join_table', [Number(button.dataset.table)])
  if (!table) return
  const { id } = table
  if (action === 'invite') {
    return dialog('Invite a player', [field('guest', 'Guest’s public player ID'), field('seat', 'Seat name')],
      'Send invitation', data => change('invite', [id, data.guest.trim(), data.seat]))
  }
  if (action === 'dismiss') {
    const seat = state.seats.find(s => s.id === Number(button.dataset.seat))
    return dialog('Remove ' + seat.name + '?',
      [description(seat.active
        ? 'This permanently removes the seat’s live pieces, decks and private grants. Chat history stays. Inviting the player again creates a new seat.'
        : 'This cancels the pending invitation.')],
      'Remove seat', () => change('dismiss', [id, seat.id]))
  }
  if (['card', 'token', 'deck'].includes(action)) return newObject(action)
  const group = chosen()
  if (action === 'left' || action === 'right') return transform(group, 0, 0, action === 'left' ? -1 : 1)
  const [item] = group
  if (!item || group.length !== 1 || item.owner !== table.seatId) return
  const ref = [item.id, item.version]
  if (['up', 'down', 'hand'].includes(action)) return change('set_face', [...ref, action])
  if (action === 'reveal' || action === 'revoke') return selectViewer(item, action === 'reveal')
  if (action === 'draw') return change('draw', ref)
  if (action === 'counter' || action === 'set-counter') {
    return dialog(action === 'counter' ? 'Attach a counter' : 'Change counter',
      [field('value', 'Value', action === 'counter' ? 1 : item.value, 'number')], 'Save counter',
      data => change(action === 'counter' ? 'add_counter' : 'set_counter', [...ref, Number(data.value)]))
  }
  if (action === 'remove-counter') return change('remove_counter', ref)
  if (action === 'plus' || action === 'minus') return change('set_counter', [...ref, item.value + (action === 'plus' ? 1 : -1)])
}

document.addEventListener('click', event => {
  const button = event.target.closest('button')
  if (!button) return
  if (button.dataset.action) dispatch(button).catch(notice)
  else if (button.dataset.piece && (!board.contains(button) || event.detail === 0)) {
    const piece = items.find(p => p.id === Number(button.dataset.piece))
    if (piece) choose([piece])
  }
})

byId('tables').addEventListener('change', event => present(state, Number(event.target.value)))
byId('chat').addEventListener('submit', async event => {
  event.preventDefault()
  const field = byId('chat-text')
  const text = field.value
  try {
    await change('chat', [table.id, text])
    if (field.value === text) field.value = ''
  } catch (error) { notice(error) }
})

function pointer(event) {
  return pointAt(board.getBoundingClientRect(), event.clientX, event.clientY)
}

function cancelDrag() {
  byId('marquee').hidden = true
  for (const element of board.querySelectorAll('.ghost')) {
    element.classList.remove('ghost')
    element.style.removeProperty('translate')
  }
  if (drag && board.hasPointerCapture(drag.pointer)) board.releasePointerCapture(drag.pointer)
  drag = undefined
}

board.addEventListener('pointerdown', event => {
  if (!event.isPrimary || event.button !== 0 || drag || busy || !table) return
  const id = Number(event.target.closest('[data-piece]')?.dataset.piece)
  const piece = items.find(p => p.id === id)
  if (piece) {
    if (event.shiftKey && actionable([...chosen(), piece])) {
      choose(selected.has(id) ? chosen().filter(p => p.id !== id) : [...chosen(), piece])
      return
    }
    if (!selected.has(id)) choose([piece])
    if (!actionable(chosen())) return
  } else if (!event.shiftKey) choose([])
  event.preventDefault()
  board.focus({ preventScroll: true })
  board.setPointerCapture(event.pointerId)
  drag = { pointer: event.pointerId, start: pointer(event), group: chosen(), box: !piece }
})

board.addEventListener('pointermove', event => {
  if (!drag || event.pointerId !== drag.pointer) return
  const end = pointer(event)
  const { start, group, box } = drag
  if (box) {
    const area = byId('marquee')
    area.hidden = false
    area.style.left = Math.min(start.x, end.x) / 12 + '%'
    area.style.top = Math.min(start.y, end.y) * 100 / 760 + '%'
    area.style.width = Math.abs(start.x - end.x) / 12 + '%'
    area.style.height = Math.abs(start.y - end.y) * 100 / 760 + '%'
    return
  }
  const { dx, dy } = boundedShift(group, end.x - start.x, end.y - start.y)
  for (const item of items.filter(p => selected.has(p.id) || selected.has(p.parent))) {
    const element = board.querySelector(`[data-piece="${item.id}"]`)
    if (!element) continue
    element.classList.add('ghost')
    element.style.translate = dx / 12 + 'cqw ' + dy / 12 + 'cqw'
  }
})

board.addEventListener('pointerup', event => {
  if (!drag || event.pointerId !== drag.pointer) return
  const { start, group, box } = drag
  const end = pointer(event)
  cancelDrag()
  if (box) {
    const added = boxSelection(items, table.seatId, start, end)
    choose(event.shiftKey && actionable(group) ? [...group, ...added] : added)
    return
  }
  const { dx, dy } = boundedShift(group, end.x - start.x, end.y - start.y)
  if (!dx && !dy) return
  const [first] = group
  const result = group.length === 1
    ? change('move_piece', [first.id, first.version, first.x + dx, first.y + dy])
    : transform(group, dx, dy, 0)
  result?.catch(notice)
})
board.addEventListener('lostpointercapture', cancelDrag)
board.addEventListener('pointercancel', cancelDrag)

document.addEventListener('keydown', event => {
  if (modal.open || !table || event.target.closest('input,textarea,select') || event.ctrlKey || event.metaKey || event.altKey) return
  if (event.key === 'Escape') { cancelDrag(); choose([]); return }
  const delta = { q: [0, 0, -1], e: [0, 0, 1], arrowleft: [-10, 0, 0], arrowright: [10, 0, 0],
    arrowup: [0, -10, 0], arrowdown: [0, 10, 0] }[event.key.toLowerCase()]
  if (!delta || !actionable(chosen())) return
  event.preventDefault()
  if (!busy && !drag) transform(chosen(), ...delta)?.catch(notice)
})

window.addEventListener('pagehide', () => connection.disconnect())
window.addEventListener('pageshow', () => connection.connect())
