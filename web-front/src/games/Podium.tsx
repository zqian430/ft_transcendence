import Avatar from '../ui/Avatar.tsx'
import type { Place } from './Leaderboard.tsx'

// gold, silver and bronze. The best is in the middle: order changes the place on the screen,
// a screen reader still reads 1, 2, 3
const steps = [
  { order: 'order-2', height: 'h-28', color: 'bg-amber-300 text-amber-950', ring: 'ring-amber-300' },
  { order: 'order-1', height: 'h-20', color: 'bg-slate-300 text-slate-800', ring: 'ring-slate-300' },
  { order: 'order-3', height: 'h-14', color: 'bg-orange-300 text-orange-950', ring: 'ring-orange-300' },
]

// the first three players of the leaderboard
function Podium({ places, userId }: { places: Place[]; userId: number }) {
  return (
    <ol className="mx-auto flex max-w-lg items-end justify-center gap-2">
      {places.map((place, index) => {
        const { order, height, color, ring } = steps[index]
        return (
          <li key={place.user_id} className={`${order} flex min-w-0 flex-1 flex-col items-center text-center`}>
            <a href={`/users/${place.user_id}`} className="flex max-w-full flex-col items-center hover:underline">
              <span className={`rounded-full ring-4 ${ring}`}>
                <Avatar userId={place.user_id} size={index === 0 ? 'size-20' : 'size-14'} />
              </span>
              <span className="mt-2 max-w-full truncate font-semibold">{place.username}</span>
            </a>
            <span className="mb-2 text-sm text-slate-500">
              {place.user_id === userId && 'You · '}
              {place.xp} XP
            </span>
            {/* the real position: equal players have the same one */}
            <span className={`${height} ${color} w-full rounded-t-lg pt-2 text-2xl font-bold`}>{place.position}</span>
          </li>
        )
      })}
    </ol>
  )
}

export default Podium
