export type Account = { username: string; email: string; password: string }
export type Result = { status: number; body: string }

export type ApiTest = {
  title: string
  expected: string
  // sends the requests of the test
  run: (account: Account) => Promise<Response[]>
  // are the answers the expected ones?
  ok: (results: Result[]) => boolean
}

function postJson(path: string, data: object): Promise<Response> {
  return fetch(path, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(data),
  })
}

// 10 logins at the same time, to reach the nginx limit
function tenLogins(): Promise<Response[]> {
  return Promise.all(
    Array.from({ length: 10 }, () =>
      postJson('/api/auth/login', { email: 'nobody@example.com', password: 'wrong-password' }),
    ),
  )
}

export const groups: { title: string; tests: ApiTest[] }[] = [
  {
    title: 'Register: POST /api/auth/register',
    tests: [
      {
        title: '1. register',
        expected: '201 {id, username} + session cookie (see the browser DevTools)',
        run: async (account) => [await postJson('/api/auth/register', account)],
        ok: (results) => results[0].status === 201,
      },
      {
        title: '2. invalid username',
        expected: '400 username: 3-20 characters...',
        run: async (account) => [await postJson('/api/auth/register', { ...account, username: 'a b' })],
        ok: (results) => results[0].status === 400,
      },
      {
        title: '3. invalid email',
        expected: '400 invalid email',
        run: async (account) => [await postJson('/api/auth/register', { ...account, email: 'not-an-email' })],
        ok: (results) => results[0].status === 400,
      },
      {
        title: '4. password shorter than 8',
        expected: '400 password: 8-128 characters',
        run: async (account) => [await postJson('/api/auth/register', { ...account, password: 'short' })],
        ok: (results) => results[0].status === 400,
      },
      {
        title: '5. username taken, in upper case (run 1 first)',
        expected: '409 username already taken',
        run: async (account) => [
          await postJson('/api/auth/register', {
            ...account,
            username: account.username.toUpperCase(),
            email: `other${Date.now()}@example.com`,
          }),
        ],
        ok: (results) => results[0].status === 409,
      },
      {
        title: '6. email taken (run 1 first)',
        expected: '409 email already taken',
        run: async (account) => [
          await postJson('/api/auth/register', { ...account, username: `u${Date.now()}` }),
        ],
        ok: (results) => results[0].status === 409,
      },
    ],
  },
  {
    title: 'Login with email: POST /api/auth/login (run 1 first)',
    tests: [
      {
        title: '7. login',
        expected: '200 {id, username} + session cookie (see the browser DevTools)',
        run: async (account) => [await postJson('/api/auth/login', account)],
        ok: (results) => results[0].status === 200,
      },
      {
        title: '8. wrong password',
        expected: '401 invalid email or password',
        run: async (account) => [await postJson('/api/auth/login', { ...account, password: 'wrong-password' })],
        ok: (results) => results[0].status === 401,
      },
      {
        title: '9. unknown email',
        expected: '401, exactly the same message as 8',
        run: async (account) => [
          await postJson('/api/auth/login', { ...account, email: `nobody${Date.now()}@example.com` }),
        ],
        ok: (results) => results[0].status === 401,
      },
      {
        title: '10. password longer than 128',
        expected: '401 invalid email or password',
        run: async (account) => [await postJson('/api/auth/login', { ...account, password: 'x'.repeat(129) })],
        ok: (results) => results[0].status === 401,
      },
    ],
  },
  {
    title: 'Session',
    tests: [
      {
        title: '11. /me logged in (run 7 first)',
        expected: '200 {id, username}',
        run: async () => [await fetch('/api/auth/me')],
        ok: (results) => results[0].status === 200 && results[0].body !== 'null',
      },
      {
        title: '12. /me without cookie',
        expected: '200 null',
        run: async () => [await fetch('/api/auth/me', { credentials: 'omit' })],
        ok: (results) => results[0].status === 200 && results[0].body === 'null',
      },
      {
        title: '13. logout, then /me',
        expected: '204, then 200 null',
        run: async () => [await fetch('/api/auth/logout', { method: 'POST' }), await fetch('/api/auth/me')],
        ok: (results) => results[0].status === 204 && results[1].status === 200 && results[1].body === 'null',
      },
    ],
  },
  {
    title: 'Bad request body',
    tests: [
      {
        title: '14. no JSON Content-Type',
        expected: '415 Content-Type must be application/json',
        run: async (account) => [
          await fetch('/api/auth/login', { method: 'POST', body: JSON.stringify(account) }),
        ],
        ok: (results) => results[0].status === 415,
      },
      {
        title: '15. malformed JSON',
        expected: '400 malformed JSON',
        run: async () => [
          await fetch('/api/auth/login', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: '{bad json',
          }),
        ],
        ok: (results) => results[0].status === 400,
      },
      {
        title: '16. missing field',
        expected: '422 missing or invalid field',
        run: async () => [await postJson('/api/auth/login', { password: 'no-email-field' })],
        ok: (results) => results[0].status === 422,
      },
    ],
  },
  {
    title: 'Rate limit of nginx (run these last: login and register then answer 429 for about 1 minute)',
    tests: [
      {
        title: '17. 10 logins at the same time',
        expected: 'some 401, then 429 {"error": ...}',
        run: () => tenLogins(),
        ok: (results) => results.some((result) => result.status === 429),
      },
      {
        title: '18. /me while rate limited',
        expected: '/me is not limited: the last answer is 200',
        run: async () => [...(await tenLogins()), await fetch('/api/auth/me')],
        ok: (results) => results[results.length - 1].status === 200,
      },
    ],
  },
]
