import { useRef, useState, type ChangeEvent } from 'react'
import { putFile } from '../api.ts'
import ErrorText from '../ui/ErrorText.tsx'
import { shrinkImage } from './shrinkImage.ts'

type AvatarPickerProps = {
  // the server has saved the new picture
  onSaved: () => void
}

// a button that opens the file window of the browser, then sends the chosen picture
function AvatarPicker({ onSaved }: AvatarPickerProps) {
  const input = useRef<HTMLInputElement>(null)
  const [error, setError] = useState('')
  const [sending, setSending] = useState(false)

  async function handleChange(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0]
    // forgets the choice: the same file can be chosen again after an error
    event.target.value = ''
    if (!file) return

    setError('')
    setSending(true)
    try {
      const newError = await putFile('/api/users/me/avatar', await shrinkImage(file))
      if (newError) setError(newError.message)
      else onSaved()
    } catch {
      // from shrinkImage: putFile never throws
      setError('This file is not a picture.')
    }
    setSending(false)
  }

  return (
    <div>
      {/* the browser's own file field cannot be styled: hidden, our button clicks on it */}
      <input ref={input} type="file" accept="image/png,image/jpeg" hidden onChange={handleChange} />
      <button
        type="button"
        disabled={sending}
        onClick={() => input.current?.click()}
        className="text-sm underline disabled:opacity-50"
      >
        {sending ? 'Sending...' : 'Change my picture'}
      </button>
      {error && <ErrorText>{error}</ErrorText>}
    </div>
  )
}

export default AvatarPicker
