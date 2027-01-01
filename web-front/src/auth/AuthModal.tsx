import { useState } from 'react'
import ForgotPasswordForm from './ForgotPasswordForm.tsx'
import GoogleButton from './GoogleButton.tsx'
import LoginForm from './LoginForm.tsx'
import Button from '../ui/Button.tsx'
import ErrorText from '../ui/ErrorText.tsx'
import Modal from '../ui/Modal.tsx'
import RegisterForm from './RegisterForm.tsx'
import ResendVerification from './ResendVerification.tsx'

type AuthModalProps = {
  // without it, the player has to log in: the popup cannot be closed
  onClose?: () => void
  // the player is now logged in: the cookie is set
  onLoggedIn: () => void
  // why the last Google sign-in failed
  googleError?: string
}

// what the login form and the register form both receive
export type AuthFormProps = {
  email: string
  onEmailChange: (email: string) => void
}

// the login popup: one window, the login form or the register form inside,
// "check your inbox" after a registration, or "forgot password".
// the pages remove it when it closes, so the password does not stay in the form
function AuthModal({ onClose, onLoggedIn, googleError }: AuthModalProps) {
  const [mode, setMode] = useState<'login' | 'register' | 'checkInbox' | 'forgotPassword'>('login')
  // kept here, so it is not lost when the player goes from one form to the other
  const [email, setEmail] = useState('')
  const login = mode === 'login'
  const formProps = { email, onEmailChange: setEmail }

  if (mode === 'checkInbox') {
    return (
      <Modal onClose={onClose} title="Check your inbox">
        <div className="flex flex-col gap-4">
          <p>
            Your account is created. We sent a link to <strong className="break-all">{email}</strong>: open it to
            verify your email and log in.
          </p>
          <ResendVerification email={email} justSent />
          <Button onClick={() => setMode('login')}>Log in</Button>
        </div>
      </Modal>
    )
  }

  if (mode === 'forgotPassword') {
    return (
      <Modal onClose={onClose} title="Forgot password">
        <ForgotPasswordForm email={email} onEmailChange={setEmail} />
        <p className="mt-4 text-center text-sm">
          <button type="button" onClick={() => setMode('login')} className="font-medium underline">
            Back to log in
          </button>
        </p>
      </Modal>
    )
  }

  return (
    <Modal onClose={onClose} title={login ? 'Log in' : 'Create an account'}>
      {/* cannot be closed: says why */}
      {!onClose && <p className="mb-4 text-sm text-slate-500">You need an account to play.</p>}
      {login ? (
        <LoginForm {...formProps} onLoggedIn={onLoggedIn} onForgotPassword={() => setMode('forgotPassword')} />
      ) : (
        <RegisterForm {...formProps} onRegistered={() => setMode('checkInbox')} />
      )}
      {/* Google creates the account if needed: same button in both modes */}
      <p className="my-4 text-center text-sm text-slate-500">or</p>
      <GoogleButton />
      {googleError && <ErrorText>{googleError}</ErrorText>}
      <p className="mt-4 text-center text-sm">
        {login ? 'No account yet? ' : 'Already have an account? '}
        <button
          type="button"
          onClick={() => setMode(login ? 'register' : 'login')}
          className="font-medium underline"
        >
          {login ? 'Create one' : 'Log in'}
        </button>
      </p>
    </Modal>
  )
}

export default AuthModal
