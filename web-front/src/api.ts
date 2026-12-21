// sends JSON to the server: returns its error message, or null if it worked
export async function postJson(path: string, body: unknown): Promise<string | null> {
  try {
    const response = await fetch(path, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
    })
    if (response.ok) return null
    // admin-server and nginx answer errors as {"error": "..."}
    const data: { error?: string } = await response.json()
    return data.error ?? `error ${response.status}`
  } catch {
    // the server cannot be reached, or its answer is not JSON
    return 'server unavailable, please try again'
  }
}
