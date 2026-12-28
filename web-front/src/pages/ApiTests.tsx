import { useState } from 'react'
import { groups, type Account, type ApiTest, type Result } from './apiTestList.ts'

// new account on each page load, so test 1 does not answer "already taken"
function randomAccount(): Account {
  const name = `test${Math.floor(Math.random() * 1_000_000)}`
  return { username: name, email: `${name}@example.com`, password: 'password123' }
}

function ApiTests() {
  const [account] = useState(randomAccount)
  // text shown under each test, by test title
  const [outputs, setOutputs] = useState<Record<string, string>>({})

  function show(title: string, text: string) {
    setOutputs((previous) => ({ ...previous, [title]: text }))
  }

  async function runTest(test: ApiTest) {
    show(test.title, 'running...')
    try {
      const results: Result[] = []
      for (const response of await test.run(account)) {
        results.push({ status: response.status, body: await response.text() })
      }
      const answers = results.map((result) => `${result.status} ${result.body}`)
      show(test.title, [test.ok(results) ? 'PASS' : 'FAIL', ...answers].join('\n'))
    } catch (error) {
      show(test.title, `FAIL (network error)\n${error}`)
    }
  }

  return (
    <main>
      <h1>API tests</h1>
      <p>Test account: {account.username}, {account.email}, {account.password}</p>
      <p>
        Login, register and new verification email share the nginx limit (10 per minute, burst 5): if a test gets 429,
        wait a few seconds and run it again.
      </p>

      {groups.map((group) => (
        <section key={group.title}>
          <h2>{group.title}</h2>
          {group.tests.map((test) => (
            <article key={test.title}>
              <h3>{test.title}</h3>
              <p>Expected: {test.expected}</p>
              <button onClick={() => runTest(test)}>Run</button>
              <pre>{outputs[test.title]}</pre>
            </article>
          ))}
        </section>
      ))}
    </main>
  )
}

export default ApiTests
