import { useEffect, useState } from 'react'

// what GET /api/auth/me returns when the player is logged in (null if not)
export type User = { id: number; username: string }

export type Session =
  | { status: 'loading' }
  | { status: 'loggedIn'; user: User }
  | { status: 'loggedOut' }
  | { status: 'error' }

export async function fetchSession(): Promise<Session> {
  try {
    const response = await fetch('/api/auth/me')
    if (!response.ok) return { status: 'error' }
    const user: User | null = await response.json()
    return user ? { status: 'loggedIn', user } : { status: 'loggedOut' }
  } catch {
    // the server cannot be reached, or its answer is not JSON
    return { status: 'error' }
  }
}

// asks the server who is logged in when the page loads, then again on refreshSession()
export function useSession() {
  const [session, setSession] = useState<Session>({ status: 'loading' })

  useEffect(() => {
    fetchSession().then(setSession)
  }, [])

  // after a login or a logout, the cookie has changed
  function refreshSession() {
    fetchSession().then(setSession)
  }

  return { session, refreshSession }
}
