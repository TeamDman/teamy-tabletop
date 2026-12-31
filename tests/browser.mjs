// The test process owns a fresh headless browser. The debugging pipe never opens a TCP port.
import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { join } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'

export async function eventually(check, description, timeout = 10_000) {
  const end = Date.now() + timeout
  while (Date.now() < end) {
    const value = await check()
    if (value) return value
    await delay(60)
  }
  throw new Error('Timed out waiting for ' + description)
}

export async function browser(folder) {
  const binary = process.env.TABLETOP_BROWSER ?? (process.platform === 'win32'
    ? join(process.env['ProgramFiles(x86)'], 'Microsoft', 'Edge', 'Application', 'msedge.exe')
    : 'chromium')
  const child = spawn(binary, [
    '--headless=new', '--disable-gpu', '--disable-background-networking', '--disable-sync',
    '--no-first-run', '--no-default-browser-check', '--disable-extensions', '--mute-audio',
    '--remote-debugging-pipe', '--user-data-dir=' + join(folder, 'headless'), 'about:blank',
  ], { windowsHide: true, stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] })
  const exited = once(child, 'exit')
  const requests = new Map()
  const errors = []
  let buffer = ''
  let serial = 0
  let sessionId
  const disconnected = () => {
    for (const request of requests.values()) request.reject(new Error('Headless browser exited'))
    requests.clear()
  }
  child.on('exit', disconnected)
  child.stdio[3].on('error', disconnected)
  child.stdio[4].on('error', disconnected)
  child.stdio[4].setEncoding('utf8')
  child.stdio[4].on('data', chunk => {
    buffer += chunk
    let end
    while ((end = buffer.indexOf('\0')) !== -1) {
      const reply = JSON.parse(buffer.slice(0, end))
      buffer = buffer.slice(end + 1)
      if (reply.method === 'Runtime.exceptionThrown') {
        errors.push(reply.params.exceptionDetails.exception?.description ?? 'Browser exception')
      }
      const pending = requests.get(reply.id)
      if (!pending) continue
      requests.delete(reply.id)
      if (reply.error) pending.reject(new Error(reply.error.message))
      else pending.resolve(reply.result)
    }
  })
  function send(method, params = {}, session = sessionId) {
    const id = ++serial
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        requests.delete(id)
        reject(new Error('No reply from headless browser for ' + method))
      }, 12_000)
      requests.set(id, {
        resolve(result) { clearTimeout(timer); resolve(result) },
        reject(error) { clearTimeout(timer); reject(error) },
      })
      child.stdio[3].write(JSON.stringify({ id, method, params, sessionId: session ?? undefined }) + '\0')
    })
  }
  async function close() {
    if (child.exitCode == null && child.signalCode == null) {
      try {
        await send('Browser.close', {}, null)
        await Promise.race([exited, delay(2500, undefined, { ref: false })])
      } catch {
        // Already disconnected, or the browser closed the pipe before acknowledging.
      }
      if (child.exitCode == null && child.signalCode == null) child.kill()
    }
    await exited
  }
  async function evaluate(expression) {
    const result = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true })
    if (result.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description ?? 'Page evaluation failed')
    return result.result.value
  }
  async function size(width, height) {
    await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false })
  }
  async function screenshot() {
    const { data } = await send('Page.captureScreenshot', { format: 'png' })
    return Buffer.from(data, 'base64')
  }
  async function point(selector) {
    return evaluate(`(() => {
      const el = document.querySelector(${JSON.stringify(selector)})
      el.scrollIntoView({block:'nearest', inline:'nearest'})
      const { left, top, width, height } = el.getBoundingClientRect()
      return { x: left + width / 2, y: top + height / 2 }
    })()`)
  }
  async function click(selector) {
    const at = await point(selector)
    await send('Input.dispatchMouseEvent', { type: 'mousePressed', ...at, button: 'left', buttons: 1, clickCount: 1 })
    await send('Input.dispatchMouseEvent', { type: 'mouseReleased', ...at, button: 'left', buttons: 0, clickCount: 1 })
  }
  async function drag(start, end) {
    await send('Input.dispatchMouseEvent', { type: 'mousePressed', ...start, button: 'left', buttons: 1, clickCount: 1 })
    await send('Input.dispatchMouseEvent', { type: 'mouseMoved', ...end, button: 'left', buttons: 1 })
    await send('Input.dispatchMouseEvent', { type: 'mouseReleased', ...end, button: 'left', buttons: 0, clickCount: 1 })
  }
  async function fill(selector, text) {
    await evaluate(`document.querySelector(${JSON.stringify(selector)}).value = ${JSON.stringify(text)}`)
  }
  function wait(expression, description) {
    return eventually(() => evaluate(expression), description)
  }
  try {
    const { targetId } = await send('Target.createTarget', { url: 'about:blank' })
    ;({ sessionId } = await send('Target.attachToTarget', { targetId, flatten: true }))
    await send('Runtime.enable')
    await send('Page.enable')
    await size(1440, 960)
    return { close, evaluate, send, size, screenshot, point, click, drag, fill, wait, errors }
  } catch (error) {
    await close()
    throw error
  }
}
