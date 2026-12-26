import { useEffect, useRef, useState } from 'react'
import type { Friend } from '../friends/useFriends.ts'

// one message of GET /api/friends/{id}/messages
export type Message = {
  id: number
  sender_id: number
  text: string
  // UTC, like 2026-12-26T22:43:38Z
  sent_at: string
}

// how many messages the server sends at most in one answer
const PAGE_SIZE = 50

// the conversation with one friend, the oldest message first: null until it is loaded
export function useMessages(friendId: number, friends: Friend[] | null) {
  const [messages, setMessages] = useState<Message[] | null>(null)
  // false: the first message of the conversation is shown
  const [hasOlder, setHasOlder] = useState(false)
  // the last message we have, to ask only for the next ones
  const lastId = useRef<number | null>(null)

  // query: '', '?after=42' or '?before=42'. null: it did not work
  async function fetchPage(query: string): Promise<Message[] | null> {
    try {
      const response = await fetch(`/api/friends/${friendId}/messages${query}`)
      return response.ok ? await response.json() : null
    } catch {
      // the server cannot be reached: we load again when the connection is back
      return null
    }
  }

  async function loadNew() {
    let page: Message[] | null
    do {
      const first = lastId.current === null
      page = await fetchPage(first ? '' : `?after=${lastId.current}`)
      if (!page) return
      const received = page

      if (first) setHasOlder(received.length === PAGE_SIZE)
      // two loads can run at the same time: a message already shown is not added twice
      setMessages((shown) => {
        const last = shown?.at(-1)?.id ?? 0
        return [...(shown ?? []), ...received.filter((message) => message.id > last)]
      })
      lastId.current = Math.max(lastId.current ?? 0, received.at(-1)?.id ?? 0)
      // a full page: there may be more
    } while (page.length === PAGE_SIZE)
  }

  async function loadOlder() {
    const first = messages?.[0]
    if (!first) return
    const page = await fetchPage(`?before=${first.id}`)
    if (!page) return
    setHasOlder(page.length === PAGE_SIZE)
    setMessages((shown) => {
      // a double click must not add the same page twice
      if (shown?.[0].id !== first.id) return shown
      return [...page, ...shown]
    })
  }

  // useFriends makes a new list each time the server says "changed": a message may have arrived
  useEffect(() => {
    if (friends) loadNew()
  }, [friends])

  return { messages, hasOlder, loadOlder }
}
