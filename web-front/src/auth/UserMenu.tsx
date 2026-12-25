import { useId } from 'react'
import { postJson } from '../api.ts'
import type { User } from './useSession.ts'

type UserMenuProps = {
  user: User
  // the server has answered the log out: ask it again who is logged in
  onSessionChange: () => void
}

const itemStyle = 'block w-full px-4 py-2 text-left hover:bg-slate-100'

// the round button in the top right corner, and the list it opens.
// built on the browser's "popover": it opens the list on a click, and closes it
// on a click outside or on the Escape key
function UserMenu({ user, onSessionChange }: UserMenuProps) {
  const menuId = useId()

  async function logOut() {
    // even if it failed: the parent then shows what the server thinks
    await postJson('/api/auth/logout', {})
    onSessionChange()
  }

  return (
    <>
      <button
        type="button"
        // the id of the list this button opens and closes
        popoverTarget={menuId}
        aria-label="User menu"
        className="flex size-10 items-center justify-center rounded-full bg-white text-slate-900 shadow hover:bg-slate-200"
      >
        {/* a head and shoulders */}
        <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" className="size-6">
          <circle cx="12" cy="8" r="4" />
          <path d="M4 20c0-4 4-6 8-6s8 2 8 6z" />
        </svg>
      </button>
      <div
        id={menuId}
        popover="auto"
        // fixed under the button, which is in the top right corner on every page
        className="fixed inset-auto top-16 right-4 w-48 rounded-lg bg-white py-1 text-slate-900 shadow-xl"
      >
        <p className="truncate border-b border-slate-200 px-4 py-2 text-sm text-slate-500">{user.username}</p>
        {/* a normal link, not react-router's: the game page has no router */}
        <a href={`/users/${user.id}`} className={itemStyle}>
          View my profile
        </a>
        <button type="button" onClick={logOut} className={itemStyle}>
          Log out
        </button>
      </div>
    </>
  )
}

export default UserMenu
