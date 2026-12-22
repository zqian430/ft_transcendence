// entry point loaded by the game page (game-front/index.html), not by our pages:
// <script type="module" src="/web/assets/popup.js"></script>
import { StrictMode, useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { postJson } from './api.ts'
import AuthModal from './auth/AuthModal.tsx'
// ?inline: the CSS comes as a string inside popup.js, so the game page needs no <link>
import css from './index.css?inline'
import { fetchSession, type Session } from './auth/useSession.ts'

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

// after a failed Google sign-in, admin-server sends the browser back to /?google_error=<code>
// (admin-server/src/oauth.rs)
function googleErrorText(code: string | null): string {
  switch (code) {
    case null:
      return ''
    case 'cancelled':
      return 'Google sign-in was cancelled'
    case 'not_configured':
      return 'Google sign-in is not available'
    case 'email_not_verified':
      return 'your Google email is not verified'
    default:
      return 'Google sign-in failed, please try again'
  }
}

const initialGoogleError = googleErrorText(new URLSearchParams(location.search).get('google_error'))
// the error is read: clean the URL, so a reload does not show it again
if (initialGoogleError) history.replaceState(null, '', location.pathname)

function LoginPopup() {
  const [open, setOpen] = useState(false)
  const [loggedIn, setLoggedIn] = useState(false)
  const [googleError, setGoogleError] = useState(initialGoogleError)

  // the button for a logged-in player, the popup for the others
  function showSession(session: Session) {
    setLoggedIn(session.status === 'loggedIn')
    if (session.status === 'loggedOut') setOpen(true)
  }

  async function logOut() {
    // even if it failed, showSession shows what the server thinks
    await postJson('/api/auth/logout', {})
    showSession(await fetchSession())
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
        <button
          type="button"
          onClick={logOut}
          className="fixed top-4 right-4 rounded bg-white px-3 py-1 text-slate-900 hover:bg-slate-200"
        >
          Log out
        </button>
      )}
      <AuthModal
        open={open}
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
    </>
  )
}

const style = document.createElement('style')
style.textContent = css
document.head.append(style)

// our own place in the page, next to the game's canvas
const root = document.createElement('div')
document.body.append(root)

createRoot(root).render(
  <StrictMode>
    <LoginPopup />
  </StrictMode>,
)
