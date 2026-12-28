// field: the name of the input that caused the error, if there is one
// code: tells which error it is, when the page has something special to do
export type ApiError = { message: string; field?: string; code?: string }

const unavailable = 'server unavailable, please try again'
const jsonHeaders = { 'Content-Type': 'application/json' }

// what the server answers. Any failure throws an error: the caller writes a .catch()
export async function getJson(path: string) {
  const response = await fetch(path)
  if (!response.ok) throw new Error(`${path}: ${response.status}`)
  return response.json()
}

// POST creates something, PUT replaces something that exists
export function postJson(path: string, body: unknown) {
  return send(path, { method: 'POST', headers: jsonHeaders, body: JSON.stringify(body) })
}

export function putJson(path: string, body: unknown) {
  return send(path, { method: 'PUT', headers: jsonHeaders, body: JSON.stringify(body) })
}

export function sendDelete(path: string) {
  return send(path, { method: 'DELETE' })
}

// the body is the file itself, not JSON
export function putFile(path: string, file: Blob) {
  return send(path, { method: 'PUT', body: file })
}

// sends a request to the server: returns its error, or null if it worked
async function send(path: string, request: RequestInit): Promise<ApiError | null> {
  try {
    const response = await fetch(path, request)
    if (response.ok) return null
    // 5xx: the server's own problem, its message ("internal error") does not help the player
    if (response.status >= 500) return { message: unavailable }
    // admin-server and nginx answer errors as {"error": "..."}, sometimes with a "field" or a "code"
    const data: { error?: string; field?: string; code?: string } = await response.json()
    return { message: data.error ?? `error ${response.status}`, field: data.field, code: data.code }
  } catch {
    // the server cannot be reached, or its answer is not JSON
    return { message: unavailable }
  }
}
