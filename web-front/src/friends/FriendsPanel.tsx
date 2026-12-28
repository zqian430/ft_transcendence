import { useEffect, useState } from 'react'
import { postJson, putJson, sendDelete, type ApiError } from '../api.ts'
import type { User } from '../auth/useSession.ts'
import Conversation from '../chat/Conversation.tsx'
import { onProfileChanged } from '../profile/profileChanged.ts'
import Badge from '../ui/Badge.tsx'
import ErrorText from '../ui/ErrorText.tsx'
import AddFriend from './AddFriend.tsx'
import FriendGroup from './FriendGroup.tsx'
import type { Friend } from './useFriends.ts'

type FriendsPanelProps = {
  user: User
  // from useFriends: null while we are not connected
  friends: Friend[] | null
  // logged out, or new name: ask the server again who is logged in
  onSessionChange: () => void
  // on the game page: the profiles open in a new tab, leaving the page would stop the game
  onGamePage?: boolean
  // during a match: no panel and no button, but still online for our friends
  inGame?: boolean
}

// the choice of the player, kept by the browser from one page to the next
const STORAGE_KEY = 'friends-panel'

// on a small screen the panel covers the page: it always starts closed
function openAtFirst(): boolean {
  return window.innerWidth >= 768 && localStorage.getItem(STORAGE_KEY) !== 'closed'
}

const smallButton = 'rounded px-2 py-1 text-sm hover:bg-slate-200'

// the panel on the right of every page: the player, their friends and the requests
function FriendsPanel({ user, friends, onSessionChange, onGamePage = false, inGame = false }: FriendsPanelProps) {
  const [open, setOpen] = useState(openAtFirst)
  const [error, setError] = useState<ApiError | null>(null)
  // changes after each new picture: another URL, so the browser loads the image again
  const [avatarVersion, setAvatarVersion] = useState(0)
  // the friend we are chatting with, null: the lists are shown
  const [chat, setChat] = useState<Friend | null>(null)
  const linkTarget = onGamePage ? '_blank' : undefined

  // leaves room for the panel: the page, or the game, takes the width that remains.
  // pr-80 = the width of the panel (w-80), md: = not on a small screen
  useEffect(() => {
    document.body.classList.toggle('md:pr-80', open && !inGame)
    return () => document.body.classList.remove('md:pr-80')
  }, [open, inGame])

  // the player has edited their profile, here or in another tab
  useEffect(
    () =>
      onProfileChanged(() => {
        setAvatarVersion((version) => version + 1)
        onSessionChange()
      }),
    [],
  )

  function show(newOpen: boolean) {
    setOpen(newOpen)
    localStorage.setItem(STORAGE_KEY, newOpen ? 'open' : 'closed')
  }

  async function logOut() {
    // even if it failed: the parent then shows what the server thinks
    await postJson('/api/auth/logout', {})
    onSessionChange()
  }

  // the list is not changed here: the server tells us when it has changed
  async function accept(id: number) {
    setError(await putJson(`/api/friends/${id}`, {}))
  }

  // refuses a request, cancels ours or removes a friend
  async function remove(id: number) {
    setError(await sendDelete(`/api/friends/${id}`))
  }

  // hidden, not removed by the parent: the connection stays open, and so does the choice open/closed
  if (inGame) return null

  const received = friends?.filter((friend) => friend.status === 'received') ?? []
  const sent = friends?.filter((friend) => friend.status === 'sent') ?? []
  const accepted = friends?.filter((friend) => friend.status === 'friend') ?? []
  const unread = accepted.reduce((total, friend) => total + friend.unread, 0)
  // connection lost: the conversation stays open, a message being written is not lost.
  // No longer a friend: not found in the list, so the conversation closes
  const chatFriend = friends ? accepted.find((friend) => friend.id === chat?.id) : chat

  if (!open) {
    return (
      <button
        type="button"
        onClick={() => show(true)}
        aria-label={`Open the friends panel, ${received.length} requests, ${unread} unread messages`}
        className="fixed top-2 right-4 flex size-10 items-center justify-center rounded-full bg-white text-slate-900 shadow hover:bg-slate-200"
      >
        {/* two people */}
        <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" className="size-6">
          <circle cx="9" cy="8" r="4" />
          <path d="M1 20c0-4 4-6 8-6s8 2 8 6z" />
          <circle cx="17" cy="9" r="3" />
          <path d="M19 20h4c0-3-2-5-6-5 1.5 1.3 2 3 2 5z" />
        </svg>
        <span className="absolute -top-1 -right-1">
          <Badge count={received.length + unread} />
        </span>
      </button>
    )
  }

  const friendActions = (friend: Friend) => (
    <>
      <button
        type="button"
        onClick={() => setChat(friend)}
        aria-label={`Chat with ${friend.username}, ${friend.unread} unread messages`}
        className={`${smallButton} flex items-center gap-1`}
      >
        <Badge count={friend.unread} />
        {/* a speech bubble */}
        <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" className="size-5">
          <path d="M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-9l-5 4v-4H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z" />
        </svg>
      </button>
      {/* the button that removes a friend is one click further: no accident.
          name: opening one menu closes the others */}
      <details name="friend-menu" className="relative">
        <summary aria-label="More" className={`${smallButton} cursor-pointer list-none`}>
          ⋯
        </summary>
        <div className="absolute right-0 z-10 flex flex-col rounded bg-white text-sm whitespace-nowrap shadow-lg ring-1 ring-slate-200">
          <a href={`/users/${friend.id}`} target={linkTarget} className="px-3 py-2 hover:bg-slate-100">
            View profile
          </a>
          <button
            type="button"
            onClick={() => remove(friend.id)}
            className="px-3 py-2 text-left text-red-600 hover:bg-slate-100"
          >
            Remove friend
          </button>
        </div>
      </details>
    </>
  )

  return (
    <aside
      aria-label="Friends"
      className="fixed inset-y-0 right-0 flex w-80 max-w-full flex-col gap-4 overflow-y-auto bg-white p-4 text-slate-900 shadow-xl"
    >
      <div className="flex items-center gap-3">
        <a href={`/users/${user.id}`} target={linkTarget} className="flex min-w-0 flex-1 items-center gap-3 hover:underline">
          <img
            src={`/api/users/${user.id}/avatar?v=${avatarVersion}`}
            alt=""
            className="size-12 shrink-0 rounded-full"
          />
          <span className="truncate font-semibold">{user.username}</span>
        </a>
        <button
          type="button"
          onClick={() => show(false)}
          aria-label="Close the friends panel"
          className="rounded px-2 text-2xl leading-none text-slate-500 hover:bg-slate-100"
        >
          ×
        </button>
      </div>
      <div className="flex gap-2 border-b border-slate-200 pb-4">
        <a href={`/users/${user.id}`} target={linkTarget} className={smallButton}>
          My profile
        </a>
        <a href="/stats" target={linkTarget} className={smallButton}>
          Leaderboard
        </a>
        <button type="button" onClick={logOut} className={smallButton}>
          Log out
        </button>
      </div>

      {chatFriend ? (
        <Conversation
          // key: another friend is another conversation, so React starts again from zero
          key={chatFriend.id}
          friend={chatFriend}
          friends={friends}
          linkTarget={linkTarget}
          onClose={() => setChat(null)}
        />
      ) : (
        <>
          <AddFriend />
          {error && <ErrorText>{error.message}</ErrorText>}

          {!friends && <p className="text-sm text-slate-500">Connecting...</p>}
          {friends?.length === 0 && <p className="text-sm text-slate-500">No friends yet.</p>}

          <FriendGroup
            title="Requests"
            friends={received}
            linkTarget={linkTarget}
            actions={(friend) => (
              <>
                <button type="button" onClick={() => accept(friend.id)} className={`${smallButton} font-semibold`}>
                  Accept
                </button>
                <button type="button" onClick={() => remove(friend.id)} className={smallButton}>
                  Refuse
                </button>
              </>
            )}
          />
          <FriendGroup
            title="Online"
            friends={accepted.filter((friend) => friend.online)}
            onOpen={setChat}
            actions={friendActions}
          />
          <FriendGroup
            title="Offline"
            friends={accepted.filter((friend) => !friend.online)}
            onOpen={setChat}
            actions={friendActions}
          />
          <FriendGroup
            title="Sent"
            friends={sent}
            linkTarget={linkTarget}
            actions={(friend) => (
              <button type="button" onClick={() => remove(friend.id)} className={smallButton}>
                Cancel
              </button>
            )}
          />
        </>
      )}
    </aside>
  )
}

export default FriendsPanel
