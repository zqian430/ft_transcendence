import Card from '../ui/Card.tsx'
import ProgressBar from '../ui/ProgressBar.tsx'
import type { Achievement } from './usePlayerGames.ts'

const trophy = 'M6 3h12v2h3v3a4 4 0 0 1-4 4 5 5 0 0 1-4 3v3h4v3H7v-3h4v-3a5 5 0 0 1-4-3 4 4 0 0 1-4-4V5h3z'
const padlock = 'M7 10V8a5 5 0 0 1 10 0v2h2v11H5V10zm2 0h6V8a3 3 0 0 0-6 0z'

function AchievementList({ achievements }: { achievements: Achievement[] }) {
  const unlockedCount = achievements.filter(({ progress, goal }) => progress === goal).length

  return (
    <Card
      title="Achievements"
      aside={
        <span className="text-sm text-slate-500">
          {unlockedCount} of {achievements.length} unlocked
        </span>
      }
    >
      <ul className="flex flex-col gap-4">
        {achievements.map(({ name, description, progress, goal }) => {
          const unlocked = progress === goal
          return (
            <li key={name} className="flex items-center gap-3">
              <span
                className={`flex size-10 shrink-0 items-center justify-center rounded-full ${unlocked ? 'bg-orange-100 text-orange-700' : 'bg-slate-100 text-slate-400'}`}
              >
                <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" className="size-5">
                  <path d={unlocked ? trophy : padlock} />
                </svg>
              </span>
              <div className="min-w-0 flex-1">
                <div className="flex justify-between gap-2">
                  <span className="font-medium">{name}</span>
                  <span className={`text-sm ${unlocked ? 'text-orange-700' : 'text-slate-500'}`}>
                    {unlocked ? 'Unlocked' : `${progress} / ${goal}`}
                  </span>
                </div>
                <p className="text-sm text-slate-500">{description}</p>
                {/* a full bar would say nothing more than "Unlocked" */}
                {!unlocked && (
                  <div className="mt-1">
                    <ProgressBar label={name} value={progress} max={goal} />
                  </div>
                )}
              </div>
            </li>
          )
        })}
      </ul>
    </Card>
  )
}

export default AchievementList
