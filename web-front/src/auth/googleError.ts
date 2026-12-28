// after a failed Google sign-in, admin-server sends the browser back to /?google_error=<code>
// (admin-server/src/auth/oauth.rs)
function googleErrorText(code: string | null): string {
  switch (code) {
    case null:
      return ''
    case 'cancelled':
      return 'Google sign-in was cancelled'
    case 'not_configured':
      return 'Google sign-in is not available'
    case 'email_not_verified':
      return 'your Google email is not verified'
    default:
      return 'Google sign-in failed, please try again'
  }
}

// the error of the page's URL, or '' if there is none
export function takeGoogleError(): string {
  const error = googleErrorText(new URLSearchParams(location.search).get('google_error'))
  // the error is read: clean the URL, so a reload does not show it again
  if (error) history.replaceState(null, '', location.pathname)
  return error
}
