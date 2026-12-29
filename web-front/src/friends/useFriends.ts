import { useEffect, useState } from 'react'
import { fetchSession } from '../auth/useSession.ts'

// one line of what GET /api/friends returns
export type Friend = {
  id: number
  username: string
  // received: they asked us. sent: we asked them
  status: 'friend' | 'received' | 'sent'
  online: boolean
  // messages from them that we have not read
  unread: number
}

const RETRY_AFTER = 5000

// the friends list, always up to date: null while we are not connected.
// called once per page, for the panel and the profile: one connection is enough.
// the open connection is also what shows us online to our friends
// userId: undefined when nobody is logged in. onUserChange: logged out, or logged in as someone else
export function useFriends(userId: number | undefined, onUserChange: () => void) {
  const [friends, setFriends] = useState<Friend[] | null>(null)

  useEffect(() => {
    // the server would refuse the connection
    if (userId === undefined) return

    let socket: WebSocket | undefined
    let timer: number | undefined
    let stopped = false
    let lastLoad = 0

    async function load() {
      const thisLoad = ++lastLoad
      try {
        const response = await fetch('/api/friends')
        if (!response.ok) return
        const list: Friend[] = await response.json()
        // an older answer can arrive after a newer one: only the last one counts
        if (thisLoad === lastLoad) setFriends(list)
      } catch {
        // the server cannot be reached: the connection closes too, then we try again
      }
    }

    function connect() {
      // http -> ws, https -> wss
      socket = new WebSocket(`${location.origin.replace('http', 'ws')}/ws/friends`)
      socket.onopen = load
      // the only message is "changed": ask for the new list
      socket.onmessage = load
      socket.onclose = () => {
        // we closed it ourselves, see the end of the effect
        if (stopped) return
        // forget the answers still on their way
        lastLoad++
        setFriends(null)
        timer = setTimeout(reconnect, RETRY_AFTER)
      }
    }

    async function reconnect() {
      // the player may have logged out in another tab, then logged in as someone else
      const session = await fetchSession()
      if (stopped) return
      if (session.status === 'error') timer = setTimeout(reconnect, RETRY_AFTER)
      else if (session.status === 'loggedIn' && session.user.id === userId) connect()
      else onUserChange()
    }

    connect()

    // after a log out: the next player must not see this list
    return () => {
      stopped = true
      // forget the answers still on their way
      lastLoad++
      clearTimeout(timer)
      socket?.close()
      setFriends(null)
    }
  }, [userId])

  return friends
}
