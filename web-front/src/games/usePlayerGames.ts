import { useEffect, useState } from 'react'
import { getJson } from '../api.ts'

// what GET /api/users/{id}/stats returns
export type Stats = { games: number; wins: number; losses: number; xp: number; level: number }

// what GET /api/users/{id}/achievements returns; unlocked when progress = goal
export type Achievement = { name: string; description: string; progress: number; goal: number }

type Player = { id: number; username: string; rank: number }

// what GET /api/users/{id}/games returns: the last 50 games, the most recent first
export type PastGame = {
  id: string
  ended_at: string
  duration_seconds: number
  nb_teams: number
  rank: number
  teammates: Player[]
  opponents: Player[]
}

export type PlayerGames = { stats: Stats; achievements: Achievement[]; games: PastGame[] }

// everything about the games of one player: null while it loads
export function usePlayerGames(userId: string): PlayerGames | 'error' | null {
  const [data, setData] = useState<PlayerGames | 'error' | null>(null)

  useEffect(() => {
    // the three requests leave together; one failure is enough to go to catch
    Promise.all([
      getJson(`/api/users/${userId}/stats`),
      getJson(`/api/users/${userId}/achievements`),
      getJson(`/api/users/${userId}/games`),
    ])
      .then(([stats, achievements, games]) => setData({ stats, achievements, games }))
      .catch(() => setData('error'))
  }, [userId])

  return data
}
