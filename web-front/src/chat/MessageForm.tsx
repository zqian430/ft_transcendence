import { useState, type FormEvent, type KeyboardEvent } from 'react'
import { postJson } from '../api.ts'
import Button from '../ui/Button.tsx'
import ErrorText from '../ui/ErrorText.tsx'

type MessageFormProps = {
  friendId: number
  onSent: () => void
}

// the field to write a message. Once sent, it appears by itself in the conversation:
// the server tells every open tab that there is something new
function MessageForm({ friendId, onSent }: MessageFormProps) {
  const [text, setText] = useState('')
  const [error, setError] = useState('')
  const [sending, setSending] = useState(false)

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    // we send the form ourselves, the page must not reload
    event.preventDefault()
    if (sending || !text.trim()) return

    setError('')
    setSending(true)
    const newError = await postJson(`/api/friends/${friendId}/messages`, { text })
    setSending(false)

    // after an error the text stays, to try again
    if (newError) return setError(newError.message)
    setText('')
    onSent()
  }

  // Enter sends, Shift + Enter starts a new line
  function handleKeyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
    // isComposing: this Enter only chooses a character (Chinese, Japanese...)
    if (event.key !== 'Enter' || event.shiftKey || event.nativeEvent.isComposing) return
    event.preventDefault()
    event.currentTarget.form?.requestSubmit()
  }

  return (
    <form className="flex flex-col gap-2" onSubmit={handleSubmit}>
      <textarea
        aria-label="Message"
        placeholder="Write a message"
        rows={2}
        // same limit as admin-server
        maxLength={500}
        value={text}
        // read-only while sending: what is typed now would be erased
        readOnly={sending}
        onChange={(event) => setText(event.target.value)}
        onKeyDown={handleKeyDown}
        className="w-full resize-none rounded border border-slate-300 px-3 py-2"
      />
      {error && <ErrorText>{error}</ErrorText>}
      <Button type="submit" disabled={sending || !text.trim()}>
        Send
      </Button>
    </form>
  )
}

export default MessageForm
