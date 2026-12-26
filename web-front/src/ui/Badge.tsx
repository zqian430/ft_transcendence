// a small red number: something new waits for the player. Nothing at all for 0
function Badge({ count }: { count: number }) {
  if (count === 0) return null

  return (
    <span className="inline-block min-w-5 rounded-full bg-red-600 px-1 text-center text-xs leading-5 text-white">
      {count > 99 ? '99+' : count}
    </span>
  )
}

export default Badge
