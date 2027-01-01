import { useEffect, useState } from 'react'
import { getJson } from '../api.ts'
import Avatar from '../ui/Avatar.tsx'
import Card from '../ui/Card.tsx'
import Podium from './Podium.tsx'

// one line of GET /api/leaderboard
export type Place = {
  position: number
  user_id: number
  username: string
  games: number
  wins: number
  xp: number
  level: number
}

// the 50 best players, then the logged-in one if they are further down
function Leaderboard({ userId }: { userId: number }) {
  const [places, setPlaces] = useState<Place[] | null>(null)
  const [message, setMessage] = useState('Loading...')

  // once, when the page appears
  useEffect(() => {
    getJson('/api/leaderboard')
      .then(setPlaces)
      .catch(() => setMessage('The leaderboard cannot be shown for now.'))
  }, [])

  if (!places) return <Card>{message}</Card>
  if (places.length === 0) return <Card>Nobody has finished a game yet. Be the first!</Card>

  // a podium needs three players; those on it are not repeated in the table
  const podium = places.length >= 3 ? places.slice(0, 3) : []
  const others = places.slice(podium.length)
  // when there is little room, only the most useful columns stay
  const wideOnly = 'hidden px-2 py-3 text-right @xl:table-cell'

  return (
    <Card>
      {podium.length > 0 && <Podium places={podium} userId={userId} />}
      {others.length > 0 && (
        <table className="w-full tabular-nums">
          <thead className="border-y border-slate-200 bg-slate-50 text-sm text-slate-500">
            <tr>
              <th className="px-2 py-3 text-left font-medium">#</th>
              {/* w-full: the names take all the room the numbers leave */}
              <th className="w-full px-2 py-3 text-left font-medium">Player</th>
              <th className="px-2 py-3 text-right font-medium">Level</th>
              <th className="px-2 py-3 text-right font-medium">XP</th>
              <th className={`${wideOnly} font-medium`}>Games</th>
              <th className={`${wideOnly} font-medium whitespace-nowrap`}>Win rate</th>
            </tr>
          </thead>
          <tbody>
            {others.map((place) => {
              const me = place.user_id === userId
              return (
                // sticky: our own line stays at the bottom of the screen until we reach its place
                <tr
                  key={place.user_id}
                  className={me ? 'sticky bottom-0 bg-orange-100 font-semibold' : 'border-b border-slate-100 hover:bg-slate-50'}
                >
                  <td className="px-2 py-3 text-slate-500">{place.position}</td>
                  <td className="px-2 py-3">
                    <a href={`/users/${place.user_id}`} className="flex items-center gap-3 hover:underline">
                      <Avatar userId={place.user_id} size="size-8" />
                      <span className="break-all">
                        {place.username}
                        {me && ' (you)'}
                      </span>
                    </a>
                  </td>
                  <td className="px-2 py-3 text-right">{place.level}</td>
                  <td className="px-2 py-3 text-right">{place.xp}</td>
                  <td className={wideOnly}>{place.games}</td>
                  <td className={wideOnly}>{Math.round((place.wins / place.games) * 100)}%</td>
                </tr>
              )
            })}
          </tbody>
        </table>
      )}
    </Card>
  )
}

export default Leaderboard
