// a link, not a fetch: the whole page goes to Google, then admin-server sends it back to /
function GoogleButton() {
  return (
    <a
      href="/api/auth/google"
      className="block w-full rounded border border-slate-300 px-4 py-2 text-center font-medium hover:bg-slate-100"
    >
      Continue with Google
    </a>
  )
}

export default GoogleButton
