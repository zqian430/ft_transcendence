// a BroadcastChannel carries messages between the tabs of the same site:
// the profile is edited in one tab while the game runs in another
const CHANNEL = 'profile-changed'

// the player has changed their name or picture
export function tellProfileChanged() {
  const channel = new BroadcastChannel(CHANNEL)
  channel.postMessage(null)
  channel.close()
}

// calls back after each change, made in this tab or in another one.
// returns the function that stops listening
export function onProfileChanged(callback: () => void) {
  const channel = new BroadcastChannel(CHANNEL)
  channel.onmessage = callback
  return () => channel.close()
}
