import type { Stats } from './usePlayerGames.ts'

// the four numbers of a player, side by side
function StatsSummary({ stats }: { stats: Stats }) {
  const numbers = [
    { label: 'Games', value: stats.games },
    { label: 'Wins', value: stats.wins },
    { label: 'Losses', value: stats.losses },
    // no game yet: no rate, and no division by zero
    { label: 'Win rate', value: stats.games ? `${Math.round((stats.wins / stats.games) * 100)}%` : '–' },
  ]

  return (
    <dl className="grid grid-cols-2 gap-4 @xl:grid-cols-4">
      {numbers.map(({ label, value }) => (
        // col-reverse: the number is above its label on the screen, after it for a screen reader
        <div key={label} className="flex flex-col-reverse rounded-xl bg-white p-4 shadow-sm ring-1 ring-slate-200">
          <dt className="text-sm text-slate-500">{label}</dt>
          <dd className="text-3xl font-bold tabular-nums">{value}</dd>
        </div>
      ))}
    </dl>
  )
}

export default StatsSummary
