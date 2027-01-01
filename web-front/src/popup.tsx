// entry point loaded by the game page (game-front/index.html), not by our pages:
// <script type="module" src="/web/assets/popup.js"></script>
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import LoginPopup from './auth/LoginPopup.tsx'
// ?inline: the CSS comes as a string inside popup.js, so the game page needs no <link>
import css from './index.css?inline'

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
