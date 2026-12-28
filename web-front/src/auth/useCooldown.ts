import { useEffect, useState } from 'react'

// same as admin-server (email_links.rs): one email per minute
const COOLDOWN = 60

// seconds to wait before asking for another email, and the function that starts the wait.
// justSent: an email was sent right before, so the wait has already started
export function useCooldown(justSent = false) {
  const [seconds, setSeconds] = useState(justSent ? COOLDOWN : 0)

  useEffect(() => {
    if (seconds === 0) return
    const timer = setTimeout(() => setSeconds(seconds - 1), 1000)
    return () => clearTimeout(timer)
  }, [seconds])

  return { seconds, startCooldown: () => setSeconds(COOLDOWN) }
}
