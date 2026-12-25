import { useEffect, useState } from 'react'
import AuthModal from './AuthModal.tsx'
import { takeGoogleError } from './googleError.ts'
import ServerDown from './ServerDown.tsx'
import UserMenu from './UserMenu.tsx'
import { fetchSession, type User } from './useSession.ts'

// what the game can call: window.openLogin()
declare global {
  interface Window {
    openLogin: () => void
  }
}

// starting the game blocks the page for a few seconds: a popup shown during that time
// would be frozen. The game removes its "Loading ..." screen once it has started
// (game-front/src/remove_loading.rs): this waits for that moment.
function gameStarted(): Promise<void> {
  return new Promise((resolve) => {
    if (!document.getElementById('loading-screen')) return resolve()
    // called each time a child of <body> is added or removed
    const observer = new MutationObserver(() => {
      if (!document.getElementById('loading-screen')) {
        observer.disconnect()
        resolve()
      }
    })
    observer.observe(document.body, { childList: true })
  })
}

// read once, when the page loads
const initialGoogleError = takeGoogleError()

// what the platform adds on the game page: the login popup, the user menu,
// or a full screen message if the server is down
function LoginPopup() {
  const [open, setOpen] = useState(false)
  // null: nobody is logged in
  const [user, setUser] = useState<User | null>(null)
  const [serverDown, setServerDown] = useState(false)
  const [googleError, setGoogleError] = useState(initialGoogleError)

  // asks the server who is logged in, then shows the right thing
  async function checkSession() {
    const session = await fetchSession()
    // the popup and the menu wait for the game, the "server down" screen does not
    if (session.status !== 'error') await gameStarted()
    setServerDown(session.status === 'error')
    setUser(session.status === 'loggedIn' ? session.user : null)
    if (session.status === 'loggedOut') setOpen(true)
  }

  useEffect(() => {
    // the game can open the popup too, for example if the session has expired
    window.openLogin = () => setOpen(true)
    checkSession()
  }, [])

  return (
    <>
      {serverDown && <ServerDown onRetry={checkSession} />}
      {user && (
        // fixed: stays in the corner, above the game's canvas
        <div className="fixed top-4 right-4">
          <UserMenu user={user} onSessionChange={checkSession} />
        </div>
      )}
      {open && (
        <AuthModal
          googleError={googleError}
          // no onClose: the game cannot be played without an account
          onLoggedIn={() => {
            setOpen(false)
            // the menu needs the player's name and id
            checkSession()
            setGoogleError('')
            // the game listens to it, then asks /api/auth/game-token
            window.dispatchEvent(new Event('loggedin'))
          }}
        />
      )}
    </>
  )
}

export default LoginPopup
