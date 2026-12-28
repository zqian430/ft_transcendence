import { useState } from 'react'
import Avatar from '../ui/Avatar.tsx'
import Card from '../ui/Card.tsx'
import type { PastGame } from './usePlayerGames.ts'

// how many games are shown before "Show all"
const FIRST_GAMES = 6

function formatDate(endedAt: string): string {
  return new Date(endedAt).toLocaleString('en', {
    dateStyle: 'medium',
    timeStyle: 'short',
    // 00:05 at midnight, not 24:05
    hourCycle: 'h23',
  })
}

// 754 seconds: 12 min 34 s
function formatDuration(seconds: number): string {
  return `${Math.floor(seconds / 60)} min ${seconds % 60} s`
}

// 1v1, 2v2, 2v2v2, or Free-for-all when more than two players are alone
function gameMode({ nb_teams, teammates }: PastGame): string {
  const teamSize = teammates.length + 1
  if (teamSize === 1 && nb_teams > 2) return 'Free-for-all'
  return Array(nb_teams).fill(teamSize).join('v')
}

function Players({ title, players }: { title: string; players: PastGame['opponents'] }) {
  if (players.length === 0) return null

  return (
    <div className="flex text-sm">
      <span className="w-10 shrink-0 leading-6 text-slate-500">{title}</span>
      <div className="flex min-w-0 flex-wrap gap-x-3 gap-y-1">
        {players.map((player) => (
          <a key={player.id} href={`/users/${player.id}`} className="flex min-w-0 items-center gap-1.5 hover:underline">
            <Avatar userId={player.id} size="size-6" />
            <span className="truncate">{player.username}</span>
          </a>
        ))}
      </div>
    </div>
  )
}

// the last results at a glance, the most recent on the left like the list below
function RecentForm({ games }: { games: PastGame[] }) {
  return (
    <ul aria-label="Last results, the most recent first" className="flex gap-1">
      {games.slice(0, 10).map(({ id, rank }) => (
        <li
          key={id}
          className={`size-5 rounded text-center text-xs leading-5 font-semibold text-white ${rank === 1 ? 'bg-green-700' : 'bg-red-700'}`}
        >
          {rank === 1 ? 'W' : 'L'}
        </li>
      ))}
    </ul>
  )
}

type GameHistoryProps = {
  games: PastGame[]
  // the logged-in player looks at their own history
  own: boolean
}

function GameHistory({ games, own }: GameHistoryProps) {
  const [showAll, setShowAll] = useState(false)
  const shown = showAll ? games : games.slice(0, FIRST_GAMES)

  return (
    <Card title="Match history" aside={games.length > 0 && <RecentForm games={games} />}>
      {games.length === 0 && (
        <div className="py-8 text-center text-slate-500">
          <p>No games yet.</p>
          {own && (
            <a href="/" className="mt-2 inline-block font-medium text-orange-700 hover:underline">
              Play your first game
            </a>
          )}
        </div>
      )}
      <ul className="flex flex-col gap-2">
        {shown.map((game) => {
          const won = game.rank === 1
          return (
            <li
              key={game.id}
              className={`flex flex-col gap-2 rounded-lg border-l-4 p-3 ${won ? 'border-green-700 bg-green-50' : 'border-red-700 bg-red-50'}`}
            >
              <div className="flex flex-wrap items-baseline justify-between gap-x-3">
                <p>
                  <span className={`font-semibold ${won ? 'text-green-800' : 'text-red-800'}`}>
                    {won ? 'Victory' : 'Defeat'}
                  </span>
                  <span className="text-sm text-slate-600">
                    {' · '}
                    {gameMode(game)}
                    {/* with two teams, victory or defeat already says the place */}
                    {game.nb_teams > 2 && ` · Place ${game.rank} of ${game.nb_teams}`}
                  </span>
                </p>
                <p className="text-sm text-slate-600">
                  <time dateTime={game.ended_at}>{formatDate(game.ended_at)}</time>
                  {' · '}
                  {formatDuration(game.duration_seconds)}
                </p>
              </div>
              <Players title="with" players={game.teammates} />
              <Players title="vs" players={game.opponents} />
            </li>
          )
        })}
      </ul>
      {games.length > shown.length && (
        <button
          type="button"
          onClick={() => setShowAll(true)}
          className="mt-3 w-full rounded-lg py-2 text-sm font-medium text-orange-700 hover:bg-orange-50"
        >
          Show the last {games.length} games
        </button>
      )}
    </Card>
  )
}

export default GameHistory
