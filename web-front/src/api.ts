// field: the name of the input that caused the error, if there is one
export type ApiError = { message: string; field?: string }

const unavailable = 'server unavailable, please try again'

// POST creates something, PUT replaces something that exists
export function postJson(path: string, body: unknown) {
  return sendJson('POST', path, body)
}

export function putJson(path: string, body: unknown) {
  return sendJson('PUT', path, body)
}

// sends JSON to the server: returns its error, or null if it worked
async function sendJson(method: string, path: string, body: unknown): Promise<ApiError | null> {
  try {
    const response = await fetch(path, {
      method,
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
    })
    if (response.ok) return null
    // 5xx: the server's own problem, its message ("internal error") does not help the player
    if (response.status >= 500) return { message: unavailable }
    // admin-server and nginx answer errors as {"error": "..."}, sometimes with a "field"
    const data: { error?: string; field?: string } = await response.json()
    return { message: data.error ?? `error ${response.status}`, field: data.field }
  } catch {
    // the server cannot be reached, or its answer is not JSON
    return { message: unavailable }
  }
}
