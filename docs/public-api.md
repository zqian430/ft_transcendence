# Public API

Lets a program outside the site read and change the saved decks of a player.

- Base URL: `https://localhost:8443`
- Requests and answers are in JSON.
- The certificate is self-signed: use `curl -k`.

## API key

Each user has one key. Log in on the site, then run this in the browser console:

```js
await (await fetch('/api/auth/api-key', { method: 'POST' })).json()
```

The key is shown only once. Asking for a new key disables the old one.
Send it with every request, in the `X-API-Key` header.

## Endpoints

| Method | URL | What it does | Success |
|---|---|---|---|
| GET | `/api/decks` | list your decks | 200 |
| GET | `/api/decks/{id}` | read one deck | 200 |
| POST | `/api/decks` | create a deck | 201 |
| PUT | `/api/decks/{id}` | replace the name and the cards of a deck | 200 |
| DELETE | `/api/decks/{id}` | delete a deck | 204, no body |

Body of POST and PUT:

```json
{
  "name": "Rush",
  "cards": ["Archer", "Bombo", "Cochonlier", "Tower", "Wall", "Fireball", "Shield", "Heal"]
}
```

- `name`: 1 to 30 characters, different from your other decks (case-insensitive).
- `cards`: exactly 8 different cards among Archer, Bombo, Cochonlier, Tower, Wall,
  Fireball, Shield, War drum, Freeze, Heal and Vision.

The answer is the deck with its `id`.

## Example

```sh
curl -k -H "X-API-Key: $KEY" https://localhost:8443/api/decks
```

## Errors

| Code | Meaning |
|---|---|
| 400 | malformed JSON, invalid id, or a rule of the deck is not respected |
| 401 | missing or invalid API key |
| 404 | this deck does not exist or is not yours |
| 409 | you already have a deck with this name |
| 415 | the `Content-Type: application/json` header is missing |
| 422 | a field is missing or has the wrong type |
| 429 | too many requests |

Most errors explain the problem: `{"error": "deck not found"}`.

## Rate limit

60 requests per minute per IP address, with bursts of up to 20 more requests.