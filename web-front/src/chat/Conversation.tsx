import { useEffect, useRef, useState } from 'react'
import { putJson } from '../api.ts'
import type { Friend } from '../friends/useFriends.ts'
import MessageForm from './MessageForm.tsx'
import { useMessages } from './useMessages.ts'

type ConversationProps = {
  friend: Friend
  // the whole list, a new one after each signal of the server: see useMessages
  friends: Friend[] | null
  // where the link to the profile opens: see FriendsPanel
  linkTarget?: string
  onClose: () => void
}

// 14:05 today, Dec 24, 14:05 before
function formatTime(sentAt: string): string {
  const date = new Date(sentAt)
  const today = date.toDateString() === new Date().toDateString()
  return date.toLocaleString('en', {
    ...(!today && { month: 'short', day: 'numeric' }),
    hour: '2-digit',
    minute: '2-digit',
    // 00:05 at midnight, not 24:05
    hourCycle: 'h23',
  })
}

// true while the player can see this tab of the browser
function usePageVisible(): boolean {
  const [visible, setVisible] = useState(!document.hidden)
  useEffect(() => {
    const update = () => setVisible(!document.hidden)
    document.addEventListener('visibilitychange', update)
    return () => document.removeEventListener('visibilitychange', update)
  }, [])
  return visible
}

// the private messages with one friend, shown in the panel instead of the lists
function Conversation({ friend, friends, linkTarget, onClose }: ConversationProps) {
  const { messages, hasOlder, loadOlder } = useMessages(friend.id, friends)
  const visible = usePageVisible()
  const list = useRef<HTMLDivElement>(null)
  const lastId = messages?.at(-1)?.id

  // what is on the screen is read, but not in a tab hidden behind another one
  useEffect(() => {
    if (visible && lastId && friend.unread > 0) {
      putJson(`/api/friends/${friend.id}/messages/read`, { last_id: lastId })
    }
  }, [visible, lastId, friend.unread])

  return (
    <section aria-label={`Chat with ${friend.username}`} className="flex min-h-0 flex-1 flex-col gap-3">
      <div className="flex items-center gap-2">
        <button
          type="button"
          onClick={onClose}
          aria-label="Back to the friends list"
          className="rounded px-2 py-1 hover:bg-slate-200"
        >
          ←
        </button>
        <a href={`/users/${friend.id}`} target={linkTarget} className="min-w-0 flex-1 truncate font-semibold hover:underline">
          {friend.username}
        </a>
        <span className="text-sm text-slate-500">{friend.online ? 'Online' : 'Offline'}</span>
      </div>

      {/* flex-col-reverse: the browser counts the scroll from the bottom, so the last message
          stays visible when a new one arrives, and nothing moves when older ones are added */}
      <div ref={list} className="flex min-h-40 flex-1 flex-col-reverse overflow-y-auto">
        {/* mb-auto: a short conversation starts at the top.
            role="log": screen readers read the new messages */}
        <div role="log" className="mb-auto flex flex-col gap-2">
          {!messages && <p className="text-sm text-slate-500">Loading...</p>}
          {messages?.length === 0 && <p className="text-sm text-slate-500">No messages yet.</p>}
          {hasOlder && (
            // overflow-anchor: the browser keeps in place the message being read, not this button
            <button type="button" onClick={loadOlder} className="text-sm underline [overflow-anchor:none]">
              Load older messages
            </button>
          )}
          {messages?.map((message) => {
            const fromFriend = message.sender_id === friend.id
            return (
              // theirs on the left, ours on the right
              <div key={message.id} className={`max-w-[85%] ${fromFriend ? 'self-start' : 'self-end'}`}>
                {/* pre-wrap keeps the line breaks, break-words cuts a very long word */}
                <p
                  className={`rounded-lg px-3 py-2 text-sm break-words whitespace-pre-wrap ${fromFriend ? 'bg-slate-200' : 'bg-slate-900 text-white'}`}
                >
                  {message.text}
                </p>
                <time dateTime={message.sent_at} className="text-xs text-slate-500">
                  {formatTime(message.sent_at)}
                </time>
              </div>
            )
          })}
        </div>
      </div>

      <MessageForm friendId={friend.id} onSent={() => list.current?.scrollTo({ top: 0 })} />
    </section>
  )
}

export default Conversation
