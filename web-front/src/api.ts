// field: the name of the input that caused the error, if there is one
export type ApiError = { message: string; field?: string }

const unavailable = 'server unavailable, please try again'

// sends JSON to the server: returns its error, or null if it worked
export async function postJson(path: string, body: unknown): Promise<ApiError | null> {
  try {
    const response = await fetch(path, {
      method: 'POST',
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
