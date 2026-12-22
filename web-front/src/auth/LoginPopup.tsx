import { useEffect, useState } from 'react'
import AuthModal from './AuthModal.tsx'
import { takeGoogleError } from './googleError.ts'
import LogoutButton from './LogoutButton.tsx'
import { fetchSession, type Session } from './useSession.ts'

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

// what the platform adds on the game page: the login popup, or the log out button
function LoginPopup() {
  const [open, setOpen] = useState(false)
  const [loggedIn, setLoggedIn] = useState(false)
  const [googleError, setGoogleError] = useState(initialGoogleError)

  // the button for a logged-in player, the popup for the others
  function showSession(session: Session) {
    setLoggedIn(session.status === 'loggedIn')
    if (session.status === 'loggedOut') setOpen(true)
  }

  useEffect(() => {
    // the game can open the popup too, for example if the session has expired
    window.openLogin = () => setOpen(true)
    // when the page opens: a player who is not logged in gets the popup,
    // once the game has started (both are asked at the same time)
    Promise.all([fetchSession(), gameStarted()]).then(([session]) => showSession(session))
  }, [])

  return (
    <>
      {loggedIn && (
        // fixed: stays in the corner, above the game's canvas
        <div className="fixed top-4 right-4">
          <LogoutButton onSessionChange={() => fetchSession().then(showSession)} />
        </div>
      )}
      {open && (
        <AuthModal
          googleError={googleError}
          // no onClose: the game cannot be played without an account
          onLoggedIn={() => {
            setOpen(false)
            setLoggedIn(true)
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
