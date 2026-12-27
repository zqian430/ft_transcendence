import type { ReactNode } from 'react'
import type { Friend } from './useFriends.ts'

type FriendGroupProps = {
  title: string
  friends: Friend[]
  // where the links to the profiles open: see FriendsPanel
  linkTarget?: string
  // a click on the line, for example to open the chat. Without it, the line opens the profile
  onOpen?: (friend: Friend) => void
  // the buttons at the end of each line
  actions: (friend: Friend) => ReactNode
}

// one part of the list, with its title: nothing at all if it is empty
function FriendGroup({ title, friends, linkTarget, onOpen, actions }: FriendGroupProps) {
  if (friends.length === 0) return null

  const lineStyle = 'flex min-w-0 flex-1 items-center gap-2'
  const pictureAndName = (friend: Friend) => (
    <>
      {/* alt="": the name is written next to it */}
      <img src={`/api/users/${friend.id}/avatar`} alt="" className="size-8 shrink-0 rounded-full" />
      <span className="truncate">{friend.username}</span>
    </>
  )

  return (
    <section>
      <h2 className="mb-1 text-xs font-semibold text-slate-500 uppercase">
        {title} ({friends.length})
      </h2>
      <ul>
        {friends.map((friend) => (
          <li key={friend.id} className="flex items-center gap-2 py-1">
            {onOpen ? (
              <button type="button" onClick={() => onOpen(friend)} className={`${lineStyle} rounded p-1 text-left hover:bg-slate-100`}>
                {pictureAndName(friend)}
              </button>
            ) : (
              <a href={`/users/${friend.id}`} target={linkTarget} className={`${lineStyle} p-1 hover:underline`}>
                {pictureAndName(friend)}
              </a>
            )}
            {actions(friend)}
          </li>
        ))}
      </ul>
    </section>
  )
}

export default FriendGroup
