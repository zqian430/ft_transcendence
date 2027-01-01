import { useEffect, useState } from 'react'

type State = 'checking' | 'up' | 'down' | 'unknown'
type Services = { adminServer: State; gameServer: State; database: State }

// HTTP code of a /health route, or 0 if nginx itself does not answer
async function getCode(url: string): Promise<number> {
  try {
    const response = await fetch(url, { cache: 'no-store' })
    return response.status
  } catch {
    return 0
  }
}

// only admin-server can see the database: if it is down, we do not know
function databaseState(adminCode: number): State {
  if (adminCode === 200) return 'up'
  if (adminCode === 503) return 'down'
  return 'unknown'
}

async function checkServices(): Promise<Services> {
  const [adminCode, gameCode] = await Promise.all([
    getCode('/status/admin-server'),
    getCode('/status/game-server'),
  ])

  return {
    // admin-server answers 503 when it runs but the database does not
    adminServer: adminCode === 200 || adminCode === 503 ? 'up' : 'down',
    gameServer: gameCode === 200 ? 'up' : 'down',
    database: databaseState(adminCode),
  }
}

function Status() {
  const [services, setServices] = useState<Services>({
    adminServer: 'checking',
    gameServer: 'checking',
    database: 'checking',
  })
  const [lastCheck, setLastCheck] = useState('-')

  useEffect(() => {
    let stopped = false
    let timer = 0

    async function check() {
      const result = await checkServices()
      if (stopped) return
      setServices(result)
      setLastCheck(new Date().toLocaleTimeString())
      // wait for the answers before planning the next check
      timer = window.setTimeout(check, 5000)
    }

    check()

    // React calls this when the player leaves the page
    return () => {
      stopped = true
      window.clearTimeout(timer)
    }
  }, [])

  return (
    <main>
      <h1>Service status</h1>
      <ul>
        <li>admin-server <strong>{services.adminServer}</strong></li>
        <li>game-server <strong>{services.gameServer}</strong></li>
        <li>database <strong>{services.database}</strong></li>
      </ul>
      <p>Last check: {lastCheck}</p>
    </main>
  )
}

export default Status
