// field: the name of the input that caused the error, if there is one
export type ApiError = { message: string; field?: string }

// sends JSON to the server: returns its error, or null if it worked
export async function postJson(path: string, body: unknown): Promise<ApiError | null> {
  try {
    const response = await fetch(path, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
    })
    if (response.ok) return null
    // admin-server and nginx answer errors as {"error": "..."}, sometimes with a "field"
    const data: { error?: string; field?: string } = await response.json()
    return { message: data.error ?? `error ${response.status}`, field: data.field }
  } catch {
    // the server cannot be reached, or its answer is not JSON
    return { message: 'server unavailable, please try again' }
  }
}
