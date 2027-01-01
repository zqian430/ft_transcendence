type ProgressBarProps = {
  // what the bar measures, for screen readers
  label: string
  value: number
  max: number
}

// divs and not <progress>: each browser draws <progress> in its own way
function ProgressBar({ label, value, max }: ProgressBarProps) {
  return (
    <div
      role="progressbar"
      aria-label={label}
      aria-valuenow={value}
      aria-valuemax={max}
      className="h-2 overflow-hidden rounded-full bg-slate-200"
    >
      <div className="h-full rounded-full bg-orange-600" style={{ width: `${(value / max) * 100}%` }} />
    </div>
  )
}

export default ProgressBar
