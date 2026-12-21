import { useEffect, useRef, type ReactNode } from 'react'

type ModalProps = {
  open: boolean
  // called when the player closes the window: close button, Escape key
  // without it, the player cannot close the window
  onClose?: () => void
  title: string
  children: ReactNode
}

// a window above the page, built on the browser's <dialog> element
function Modal({ open, onClose, title, children }: ModalProps) {
  const dialog = useRef<HTMLDialogElement>(null)

  // <dialog> is opened and closed by calling its methods, not by a prop
  useEffect(() => {
    if (open) dialog.current?.showModal()
    else dialog.current?.close()
  }, [open])

  return (
    <dialog
      ref={dialog}
      onClose={onClose}
      // which actions of the player close it: Escape, or nothing
      closedby={onClose ? 'closerequest' : 'none'}
      className="m-auto w-11/12 max-w-sm rounded-lg bg-white p-6 text-slate-900 shadow-xl backdrop:bg-black/60"
    >
      <div className="mb-4 flex items-center justify-between">
        <h2 className="text-xl font-semibold">{title}</h2>
        {onClose && (
          <button
            type="button"
            onClick={onClose}
            aria-label="Close"
            className="rounded px-2 text-2xl leading-none text-slate-500 hover:bg-slate-100"
          >
            ×
          </button>
        )}
      </div>
      {children}
    </dialog>
  )
}

export default Modal
