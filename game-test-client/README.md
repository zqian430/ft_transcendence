# Client de test du game-server

Page web statique (HTML/CSS/JS, sans build ni dépendance) pour tester le game-server à la main,
surtout la **création du deck**. Elle ne modifie rien dans `game-server/`.

## Lancer

Depuis la racine du projet (`Transcendance/`) :

```bash
# 1. clés JWT (si elles n'existent pas encore ; c'est la même règle que le Makefile)
make secrets/jwt_public.pem

# 2. le game-server en local (terminal 1)
cd game-server
GAME_SERVER_PORT=4000 JWT_PUBLIC_KEY_FILE=../secrets/jwt_public.pem cargo run -p game-server

# 3. servir la RACINE du projet (terminal 2), pour que la page lise game-server/engine/cards.json
cd ..   # racine Transcendance/
python3 -m http.server 8080
```

Puis ouvrir <http://localhost:8080/game-test-client/>.

Au premier lancement, ouvrir **Réglages** et coller (ou choisir) `secrets/jwt_private.pem`.
La page signe elle-même un token par joueur (`sub`, `name`, `exp`, Ed25519, comme `admin-server/src/game_token.rs`),
donc pas besoin de l'admin-server ni de la base. La clé est gardée dans le `localStorage` du navigateur :
c'est la clé de dev locale, ne pas utiliser ça avec une vraie clé.

Il faut un navigateur récent (Ed25519 dans WebCrypto : Chrome 137+, Firefox 129+, Safari 17+).
Sinon, `sh game-test-client/token.sh alice` affiche un token à coller dans « token manuel ».

## Ce qu'on peut tester

- **Plusieurs joueurs dans la même page** : une colonne = une connexion WebSocket (`+ Client`).
- **Deck** (`Deck › AddCard / RemoveCard / ReplaceCard / ResetDeck`) :
  clic sur une carte du catalogue = `AddCard`, clic sur une carte du deck = `RemoveCard`,
  champ libre pour envoyer des noms qui n'existent pas, `ReplaceCard`, `ResetDeck`, « par défaut » (10 premières cartes).
  Le serveur ne confirme jamais une commande réussie, il ne répond qu'aux erreurs. Le client prédit donc
  chaque commande avec les mêmes règles que `server/src/lobby/deck.rs` et affiche ✓/✗ selon ce que le serveur renvoie.
- **Scénario de test du deck** (bouton dans chaque colonne) : 31 vérifications enchaînées
  (deck vide, carte inconnue, doublon, deck plein, ReplaceCard dans tous les cas, `JoinQueue` refusé tant que le deck
  n'a pas 10 cartes, deck verrouillé en file d'attente, champ JSON en trop…).
- **Matchmaking** : `JoinQueue Solo/Duo`, `LeaveQueue`, pour un ou tous les clients.
- **Partie** : choix d'élément, `Snapshot` (élixir, joueurs, invitations, alliances, carte), carte hexagonale
  (survol = coordonnées monde et hex, clic = `PlayCard` avec la carte sélectionnée), `CardPlayed` dessinés sur la carte,
  `NewHand`, élixir estimé, alliances, `Surrender`, événements spéciaux, `Resync` (renvoie `ChoseElement` pour avoir un `Snapshot`).
- **Chat** global et privé, **journal** de tous les messages (clic = JSON déplié), **envoi de JSON brut** avec des modèles.

## Ce que le client a remarqué sur le serveur

- La main de départ n'est jamais envoyée : `NewHand` n'arrive qu'au premier rafraîchissement (45 s), et le `Snapshot`
  ne contient pas la main. Avant ça, le client propose les cartes du deck (le serveur répond `card X is not in your hand` si besoin).
- L'élixir n'est envoyé que dans le `Snapshot` (après `ChoseElement` ou une reconnexion) : le client l'estime (+1/s, max 10).
- Avant `ChoseElement`, les commandes de jeu sont ignorées sans réponse (seulement un `warn!` côté serveur).
- Le deck d'un joueur reste en mémoire dans le lobby après sa déconnexion (il le retrouve en se reconnectant).
- `ResetDeck` s'envoie sans `payload` : `{"type":"Deck","payload":{"type":"ResetDeck"}}`.
