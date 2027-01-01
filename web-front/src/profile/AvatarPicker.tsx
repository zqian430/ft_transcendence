import { useRef, useState, type ChangeEvent } from 'react'
import ErrorText from '../ui/ErrorText.tsx'
import { shrinkImage } from './shrinkImage.ts'

type AvatarPickerProps = {
  // the picture the player has now
  currentUrl: string
  // a new picture is chosen, ready to be sent: nothing is saved here
  onPick: (picture: Blob) => void
}

// shows the picture, and a button that opens the file window of the browser to choose another one
function AvatarPicker({ currentUrl, onPick }: AvatarPickerProps) {
  const input = useRef<HTMLInputElement>(null)
  const [error, setError] = useState('')
  // address of the chosen picture, which is only in the memory of the browser. '': nothing chosen
  const [preview, setPreview] = useState('')

  async function handleChange(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0]
    // forgets the choice: the same file can be chosen again after an error
    event.target.value = ''
    if (!file) return

    setError('')
    try {
      const picture = await shrinkImage(file)
      setPreview(URL.createObjectURL(picture))
      onPick(picture)
    } catch {
      setError('This file is not a picture.')
    }
  }

  return (
    <div className="flex items-center gap-4">
      <img
        src={preview || currentUrl}
        alt=""
        // once the picture is on the screen, its address is useless: this frees the memory
        onLoad={() => URL.revokeObjectURL(preview)}
        className="size-16 shrink-0 rounded-full"
      />
      <div>
        {/* the browser's own file field cannot be styled: hidden, our button clicks on it */}
        <input ref={input} type="file" accept="image/png,image/jpeg" hidden onChange={handleChange} />
        <button type="button" onClick={() => input.current?.click()} className="text-sm underline">
          Change my picture
        </button>
        {error && <ErrorText>{error}</ErrorText>}
      </div>
    </div>
  )
}

export default AvatarPicker
