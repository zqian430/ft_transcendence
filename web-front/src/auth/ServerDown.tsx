import { useState } from 'react'
import Button from '../ui/Button.tsx'

type ServerDownProps = {
  // asks the server again; this screen is removed if it answers
  onRetry: () => Promise<void>
}

// covers the whole game page: without the server, nobody can log in or play
function ServerDown({ onRetry }: ServerDownProps) {
  const [trying, setTrying] = useState(false)

  async function retry() {
    setTrying(true)
    await onRetry()
    setTrying(false)
  }

  return (
    // z-10000: above the game's "Loading ..." screen (9999 in game-front/index.html)
    <main className="fixed inset-0 z-10000 flex flex-col items-center justify-center gap-4 bg-slate-900 p-6 text-center text-white">
      <div role="alert">
        <h1 className="mb-2 text-2xl font-semibold">Server unavailable</h1>
        <p>The game cannot be reached right now.</p>
      </div>
      <Button variant="light" onClick={retry} disabled={trying}>
        {trying ? 'Trying...' : 'Try again'}
      </Button>
      <a href="/status" className="text-sm underline">
        See the service status
      </a>
    </main>
  )
}

export default ServerDown
