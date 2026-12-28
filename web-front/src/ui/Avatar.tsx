type AvatarProps = {
  userId: number
  // a Tailwind size: size-8
  size: string
}

// alt="": the name is always written next to it, a screen reader must not say it twice
function Avatar({ userId, size }: AvatarProps) {
  return <img src={`/api/users/${userId}/avatar`} alt="" loading="lazy" className={`${size} shrink-0 rounded-full`} />
}

export default Avatar
