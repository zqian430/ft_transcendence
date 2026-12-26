import type { ReactNode } from 'react'
import type { Friend } from './useFriends.ts'

type FriendGroupProps = {
  title: string
  friends: Friend[]
  // where the links to the profiles open: see FriendsPanel
  linkTarget?: string
  // the buttons at the end of each line
  actions: (friend: Friend) => ReactNode
}

// one part of the list, with its title: nothing at all if it is empty
function FriendGroup({ title, friends, linkTarget, actions }: FriendGroupProps) {
  if (friends.length === 0) return null

  return (
    <section>
      <h2 className="mb-1 text-xs font-semibold text-slate-500 uppercase">
        {title} ({friends.length})
      </h2>
      <ul>
        {friends.map((friend) => (
          <li key={friend.id} className="flex items-center gap-2 py-1">
            <a
              href={`/users/${friend.id}`}
              target={linkTarget}
              className="flex min-w-0 flex-1 items-center gap-2 hover:underline"
            >
              {/* alt="": the name is written next to it */}
              <img src={`/api/users/${friend.id}/avatar`} alt="" className="size-8 shrink-0 rounded-full" />
              <span className="truncate">{friend.username}</span>
            </a>
            {actions(friend)}
          </li>
        ))}
      </ul>
    </section>
  )
}

export default FriendGroup
