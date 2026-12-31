export const byId = id => document.getElementById(id)

function node(tag, text, className = '') {
  const el = document.createElement(tag)
  if (text != null) el.textContent = text
  if (className) el.className = className
  return el
}

function symbol(name) {
  const ns = 'http://www.w3.org/2000/svg'
  const svg = document.createElementNS(ns, 'svg')
  const use = document.createElementNS(ns, 'use')
  use.setAttribute('href', '/art.svg#' + name)
  svg.setAttribute('aria-hidden', 'true')
  svg.append(use)
  return svg
}

function button(action, title, className = '') {
  const element = node('button', title, className)
  element.type = 'button'
  element.dataset.action = action
  return element
}

export function setOptions(select, options, selected = '') {
  select.replaceChildren(...options.map(([value, label]) => {
    const option = node('option', label)
    option.value = value
    option.selected = String(value) === String(selected)
    return option
  }))
}

export function field(name, label, value = '', type = 'text', options = []) {
  const wrapper = node('label', label)
  const input = node(type === 'textarea' || type === 'select' ? type : 'input')
  input.name = name
  input.required = true
  if (type === 'select') {
    setOptions(input, options, value)
  } else {
    if (type !== 'textarea') input.type = type
    input.value = value
    input.autocomplete = 'off'
  }
  wrapper.append(input)
  return wrapper
}

export function clearPrivateState() {
  for (const id of ['pieces', 'hand', 'seats', 'messages', 'details', 'actions', 'tables', 'fields', 'invitations']) {
    byId(id).replaceChildren()
  }
  byId('chat-text').value = ''
  byId('item-label').textContent = 'Table tools'
  for (const id of ['lobby', 'selection-info', 'seats-count', 'hand-count', 'hand-caption', 'modal-title', 'form-error', 'notice']) {
    byId(id).textContent = ''
  }
  byId('notice').hidden = true
  byId('profile').textContent = 'Player ID'
  byId('profile').disabled = true
  byId('modal').close()
  for (const id of ['landing', 'workspace', 'route', 'invitations']) byId(id).hidden = true
  byId('waiting').hidden = false
}

export function room(state, table) {
  const active = state.tables.filter(t => t.active)
  const offers = state.tables.filter(t => !t.active)
  byId('waiting').hidden = true
  byId('landing').hidden = !!table
  byId('workspace').hidden = !table
  byId('route').hidden = !table
  byId('profile').disabled = false
  byId('profile').textContent = table ? table.seat + ' · ID' : 'Player ID'
  byId('invitations').hidden = !offers.length
  byId('invitations').replaceChildren(...offers.map(t => {
    const join = button('join', `Join ${t.lobby} / ${t.name} as ${t.seat}`)
    join.dataset.table = t.id
    return join
  }))
  if (!table) return
  byId('lobby').textContent = table.lobby
  setOptions(byId('tables'), active.map(t => [t.id, t.name + ' · #' + t.id]), table.id)
  byId('invite').hidden = !table.host
  const seats = state.seats.filter(s => s.table === table.id)
  byId('seats-count').textContent = seats.filter(s => s.active).length
  byId('seats').replaceChildren(...seats.map(s => {
    const person = node('div', null, 'person')
    person.title = 'Seat #' + s.id
    person.append(node('span', [...s.name][0]?.toUpperCase(), 'avatar'),
      node('strong', s.name + (s.id === table.seatId ? ' (you)' : '')),
      node('small', !s.active ? 'Invited' : s.connected ? 'Live' : 'Seated', s.connected ? 'online' : ''))
    if (table.host && s.id !== table.seatId) {
      const dismiss = button('dismiss', '×', 'close')
      dismiss.dataset.seat = s.id
      dismiss.setAttribute('aria-label', 'Remove ' + s.name)
      dismiss.title = 'Remove ' + s.name
      person.append(dismiss)
    }
    return person
  }))
  const log = byId('messages')
  const atEnd = log.scrollHeight - log.scrollTop - log.clientHeight < 16
  const messages = state.messages.filter(m => m.table === table.id)
  log.replaceChildren(...messages.map(m => {
    const line = node('p')
    const current = seats.some(s => s.id === m.seatId)
    const author = node('strong', current ? m.author : m.author + ' (former #' + m.seatId + ')')
    author.title = 'Seat #' + m.seatId
    line.append(author, document.createTextNode(m.text))
    return line
  }))
  if (!messages.length) log.append(node('small', 'Messages are visible to everyone seated here.'))
  if (atEnd) log.scrollTop = log.scrollHeight
}

function faceIcon(piece) {
  return piece.side === 'down' || piece.kind === 'deck' ? 'star' : ['sun', 'bloom', 'summit'][piece.id % 3]
}

export function position(element, x, y) {
  element.style.setProperty('--x', x / 12 + '%')
  element.style.setProperty('--y', y * 100 / 760 + '%')
}

function face(piece, mine, selected, offset) {
  const inHand = piece.side === 'hand'
  const el = node('button')
  const label = piece.kind === 'counter' ? String(piece.value) : piece.title || 'Face down'
  el.dataset.piece = piece.id
  el.dataset.version = piece.version
  el.setAttribute('aria-pressed', String(selected))
  el.setAttribute('aria-label', `${label}, ${piece.kind}, ${piece.side}, #${piece.id}`)
  el.title = `${label} · #${piece.id}`
  if (inHand) {
    el.className = 'hand-card' + (mine ? '' : ' shared')
    el.append(symbol(faceIcon(piece)), node('span', mine ? label : 'Revealed · ' + label))
  } else {
    el.className = 'piece ' + piece.kind + ' ' + piece.side
    if (piece.kind === 'counter') {
      position(el, piece.x + 39 - (offset % 3) * 34, piece.y - 52 + Math.floor(offset / 3) * 34)
      el.textContent = label
      el.title = 'Counter #' + piece.id
    } else {
      position(el, piece.x, piece.y)
      el.style.setProperty('--angle', piece.turns * 90 + 'deg')
      if (piece.kind !== 'token') {
        el.append(node('small', piece.kind === 'deck' ? piece.value : '✦', 'serial'), symbol(faceIcon(piece)))
        if (piece.side === 'up') el.style.setProperty('--tone', ['#ad4b2a', '#365275', '#296653'][piece.id % 3])
      }
      el.append(node('span', piece.side === 'down' ? 'Face down' : label))
    }
  }
  el.classList.toggle('selected', selected)
  el.classList.toggle('mine', mine)
  return el
}

export function objects(items, table, selected) {
  const focused = document.activeElement?.dataset.piece
  const board = document.createDocumentFragment()
  const hand = document.createDocumentFragment()
  const offsets = new Map()
  for (const piece of items) {
    const offset = offsets.get(piece.parent) ?? 0
    const el = face(piece, piece.owner === table.seatId, selected.has(piece.id), offset)
    if (piece.parent) offsets.set(piece.parent, offset + 1)
    if (piece.side === 'hand') hand.append(el)
    else board.append(el)
  }
  byId('empty').hidden = board.childElementCount > 0
  byId('hand-count').textContent = items.filter(p => p.side === 'hand' && p.owner === table.seatId).length
  byId('hand-caption').textContent = items.some(p => p.side === 'hand' && p.owner !== table.seatId)
    ? 'Includes private reveals' : 'Private by default'
  byId('pieces').replaceChildren(board)
  byId('hand').replaceChildren(hand)
  if (focused) document.querySelector(`[data-piece="${Number(focused)}"]`)?.focus({ preventScroll: true })
}

export function inspect(chosen, table, seats) {
  const label = byId('item-label')
  const detail = byId('details')
  const actions = byId('actions')
  const add = (action, title) => actions.append(button(action, title))
  actions.replaceChildren()
  byId('selection-info').textContent = chosen.length ? chosen.length + ' selected' : 'Drag to box select'
  if (!chosen.length) {
    label.textContent = 'Table tools'
    detail.textContent = 'Drag a piece to move it. Shift-click for a group. Use Q and E to rotate, or arrow keys to nudge.'
    return
  }
  const [item] = chosen
  const one = chosen.length === 1
  const owner = seats.find(s => s.id === item.owner)?.name ?? 'Unknown'
  label.textContent = one ? item.title || (item.parent ? 'Counter · ' + item.value : 'Face down') : chosen.length + ' objects'
  const state = item.parent ? 'Attached to #' + item.parent
    : item.side === 'hand' ? 'In hand' : item.side === 'down' ? 'Face down' : 'On table'
  detail.textContent = one ? `#${item.id} · ${owner} · ${state}` : 'Rotate around the group centre or drag to move together.'
  if (!chosen.every(p => p.owner === table.seatId)) return
  if (item.sharedWith.length) detail.append(node('p', 'Shown to ' + item.sharedWith.join(', ')))
  if (!item.parent && item.side !== 'hand') {
    add('left', '↶ Left (Q)')
    add('right', '↷ Right (E)')
    if (one) add('counter', '+ Counter')
  }
  if (!one) return
  switch (item.kind) {
    case 'deck':
      detail.append(node('p', item.value + ' cards remaining'))
      if (item.value > 0) add('draw', 'Draw')
      break
    case 'card':
      if (item.side !== 'up') add('up', 'Face up')
      if (item.side !== 'down') add('down', 'Face down')
      if (item.side !== 'hand') add('hand', 'To hand')
      if (item.side !== 'up') add('reveal', 'Reveal to…')
      if (item.sharedWith.length) add('revoke', 'Revoke…')
      break
    case 'counter':
      add('minus', '−1')
      add('plus', '+1')
      add('set-counter', 'Set value')
      add('remove-counter', 'Remove')
      break
  }
}
