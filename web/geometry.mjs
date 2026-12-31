export function decode([identity, tables, seats, pieces, messages]) {
  return {
    identity,
    tables: tables.map(([id, lobbyId, lobby, name, host, seatId, seat, active]) =>
      ({ id, lobbyId, lobby, name, host, seatId, seat, active })),
    seats: seats.map(([id, table, name, connected, active]) => ({ id, table, name, connected, active })),
    pieces: pieces.map(([id, table, owner, version, [x, y, turns], kind, title, side, parent, value, sharedWith]) =>
      ({ id, table, owner, version, x, y, turns, kind, title, side, parent, value, sharedWith })),
    messages: messages.map(([id, table, author, text, seatId]) => ({ id, table, author, text, seatId })),
  }
}

export function pointAt(rect, clientX, clientY) {
  return {
    x: Math.round((clientX - rect.left) * 1200 / rect.width),
    y: Math.round((clientY - rect.top) * 760 / rect.height),
  }
}

export function boxSelection(pieces, seat, start, end) {
  const inRange = (value, a, b) => Math.min(a, b) <= value && value <= Math.max(a, b)
  return pieces.filter(item => item.owner === seat && !item.parent && item.side !== 'hand'
    && inRange(item.x, start.x, end.x) && inRange(item.y, start.y, end.y))
}

export function boundedShift(items, dx, dy) {
  const clamp = (delta, coords, max) => Math.max(80 - Math.min(...coords), Math.min(delta, max - Math.max(...coords)))
  return {
    dx: clamp(dx, items.map(item => item.x), 1120),
    dy: clamp(dy, items.map(item => item.y), 680),
  }
}

export function parseDeck(text) {
  return text.split(/\r?\n/u).map(line => line.trim()).filter(Boolean)
}

export function handles(items) {
  return items.map(({ id, version }) => [id, version])
}
