import type { Stats } from '../games/usePlayerGames.ts'

// same value as in the database: admin-server/migrations/0013_create_player_stats.sql
export const XP_PER_LEVEL = 500

type LevelAvatarProps = {
  src: string
  // null: still loading, or the server failed
  stats: Stats | null
}

// the picture of a player, in a ring that fills up with the XP of their level.
// aria-hidden: the level and the XP are also written next to it
function LevelAvatar({ src, stats }: LevelAvatarProps) {
  const percent = stats ? ((stats.xp % XP_PER_LEVEL) / XP_PER_LEVEL) * 100 : 0

  return (
    <div aria-hidden="true" className="relative shrink-0">
      <div
        className="rounded-full p-1.5"
        style={{
          background: `conic-gradient(var(--color-orange-600) ${percent}%, var(--color-slate-200) ${percent}%)`,
        }}
      >
        <img src={src} alt="" className="size-28 rounded-full border-4 border-white bg-white" />
      </div>
      {stats && (
        <span className="absolute -bottom-2 left-1/2 -translate-x-1/2 rounded-full bg-orange-700 px-3 py-0.5 text-sm font-bold whitespace-nowrap text-white ring-2 ring-white">
          Lvl {stats.level}
        </span>
      )}
    </div>
  )
}

export default LevelAvatar
