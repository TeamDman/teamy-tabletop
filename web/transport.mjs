import { decode } from './geometry.mjs'

const targets = new Map([
  ['http://127.0.0.1:6178', ['http://127.0.0.1:6177', 'teamy-tabletop-dev']],
  ['http://127.0.0.1:6180', ['http://127.0.0.1:6179', 'teamy-tabletop-test']],
])

// Browsers exchange a long-lived session token for a short-lived WebSocket ticket.
// No URL parameter can select a different host or the CLI's profile store.
export class TableConnection {
  #origin
  #db
  #token
  #key
  #socket
  #retry
  #attempt = 0
  #epoch = 0
  #subscribed = false
  #stop
  #read = Promise.resolve()
  #queued
  #status
  #present

  constructor(origin, status, present) {
    const target = targets.get(origin)
    if (!target) throw new Error('Open the local Teamy Tabletop URL')
    const [api, name] = target
    this.#origin = api
    this.#db = api + '/v1/database/' + name
    this.#key = 'tabletop:' + name
    this.#status = status
    this.#present = present
  }

  disconnect() {
    ++this.#epoch
    this.#subscribed = false
    this.#stop?.abort()
    this.#queued = undefined
    this.#read = Promise.resolve()
    clearTimeout(this.#retry)
    this.#socket?.close()
    this.#socket = undefined
    this.#present(null)
  }

  async #post(url, body, authenticated = true) {
    const headers = { 'Content-Type': 'application/json' }
    if (authenticated) headers.Authorization = 'Bearer ' + this.#token
    const response = await fetch(url, {
      method: 'POST', headers, body: JSON.stringify(body), redirect: 'error', cache: 'no-store',
      signal: AbortSignal.any([this.#stop.signal, AbortSignal.timeout(15_000)]),
    })
    if (!response.ok) {
      const error = new Error('Local database returned HTTP ' + response.status)
      error.status = response.status
      throw error
    }
    return response.json()
  }

  async connect() {
    this.disconnect()
    this.#stop = new AbortController()
    const epoch = this.#epoch
    this.#status('connecting')
    const retry = error => {
      if (epoch !== this.#epoch) return
      this.disconnect()
      if (error?.status === 401 || error?.status === 403) {
        this.#status('offline', 'The local server rejected this session. Check its signing keys or open a fresh browser session.')
        return
      }
      const problem = error?.status ? 'Database HTTP ' + error.status
        : error instanceof SyntaxError ? 'Unexpected database response'
        : 'Check that the local database is running'
      this.#status('offline', problem + '. Retrying automatically.')
      this.#retry = setTimeout(() => this.connect(), Math.min(15_000, 600 * 2 ** this.#attempt++))
    }
    try {
      this.#token = sessionStorage.getItem(this.#key)
      if (!this.#token) {
        const issued = await this.#post(this.#origin + '/v1/identity', undefined, false)
        if (epoch !== this.#epoch) return
        this.#token = issued.token
        sessionStorage.setItem(this.#key, issued.token)
      }
      const ticket = await this.#post(this.#origin + '/v1/identity/websocket-token')
      if (epoch !== this.#epoch) return
      const url = new URL(this.#db + '/subscribe')
      url.protocol = 'ws:'
      url.searchParams.set('token', ticket.token)
      const socket = new WebSocket(url, 'v1.json.spacetimedb')
      this.#socket = socket
      socket.onclose = retry
      socket.onerror = retry
      socket.onmessage = event => {
        if (epoch !== this.#epoch) return
        let message
        try {
          message = JSON.parse(event.data)
        } catch (error) {
          retry(error)
          return
        }
        if (message.IdentityToken) {
          socket.send(JSON.stringify({ CallReducer: { reducer: 'mark_present', args: '[]', request_id: 0, flags: 1 } }))
          socket.send(JSON.stringify({ Subscribe: { query_strings: ['SELECT * FROM my_changes'], request_id: 1 } }))
        } else if (message.InitialSubscription) {
          this.#subscribed = true
          this.refresh().catch(retry)
        } else if (this.#subscribed && (message.TransactionUpdate || message.TransactionUpdateLight)) {
          this.refresh().catch(retry)
        } else {
          retry(new SyntaxError('Unsupported subscription message'))
        }
      }
    } catch (error) {
      retry(error)
    }
  }

  // Serialize reads and coalesce notices that arrive during one read.
  // A write waits for a read started after its receipt. Later notifications
  // cannot starve that promise or overwrite the result out of order.
  refresh() {
    if (!this.#subscribed) return Promise.reject(new Error('Wait for the table to reconnect'))
    if (this.#queued) return this.#queued
    const epoch = this.#epoch
    this.#queued = this.#read.then(async () => {
      if (epoch !== this.#epoch) return
      this.#queued = undefined
      const state = decode(await this.#post(this.#db + '/call/observe', []))
      if (epoch !== this.#epoch || !this.#subscribed) return
      this.#present(state)
      this.#status('live')
      this.#attempt = 0
    })
    this.#read = this.#queued
    return this.#queued
  }

  async mutate(name, args) {
    const epoch = this.#epoch
    if (!this.#subscribed || this.#socket?.readyState !== WebSocket.OPEN) throw new Error('Wait for the table to reconnect')
    let receipt
    try {
      receipt = await this.#post(this.#db + '/call/' + name, args)
    } catch {
      throw new Error('Could not confirm the change. Check the table before retrying.')
    }
    if (epoch !== this.#epoch) throw new Error('Connection changed. Check the current table.')
    const [id, error] = receipt
    if (error) throw new Error(error)
    if (!id) throw new Error('Invalid response from the local module')
    await this.refresh()
    if (epoch !== this.#epoch) throw new Error('Connection changed. Check the current table.')
    return id
  }
}
