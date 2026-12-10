'use strict';

// ===========================================================================
// constants (mirror of the game-server ones)
// ===========================================================================

const HAND_SIZE = 5;              // engine/src/constants.rs
const DECK_SIZE = 2 * HAND_SIZE;  // lobby/deck.rs: deck must contain 2 * HAND_SIZE cards
const MAX_ELIXIR = 10;
const STARTING_ELIXIR = 10;
const HAND_REFRESH_SECS = 45;
const ELEMENTS = ['Fire', 'Water', 'Air', 'Earth'];
const SQRT3 = Math.sqrt(3);
const TERRAIN_COLORS = {
  Water: '#1e46a0', Mud: '#8b4513', Desert: '#d9a066',
  Plain: '#7fcf7f', Forest: '#3f8a3a', Mountain: '#6e695f',
};
const MAP_SCALES = [6, 9, 13];         // px per world unit (hex radius)
const STORAGE_KEY = 'game-test-client';
const CARDS_URL = '../game-server/engine/cards.json';
const MAX_LOG = 500;
const NO_ERROR_WINDOW_MS = 350;        // a deck command without error after this delay is considered accepted
// every error the lobby can send for a deck command (lobby/deck.rs, lobby/mod.rs, client/mod.rs)
const DECK_ERROR_RE = /^(unknown card |deck is |can't edit deck|too many messages|invalid command: \{"type":"Deck")|( already in deck| not in deck)$/;
const ALLIANCE_FIELD = {
  RequestAlliance: 'to_player', AcceptAlliance: 'from_player',
  RejectAlliance: 'from_player', BreakAlliance: 'with_player',
};

// ===========================================================================
// protocol: messages sent by the client (protocol/src/messages.rs, exchange.rs)
// every enum is adjacently tagged: {"type": Variant, "payload": content}
// ===========================================================================

const Msg = {
  addCard: (name) => ({ type: 'Deck', payload: { type: 'AddCard', payload: { name } } }),
  removeCard: (name) => ({ type: 'Deck', payload: { type: 'RemoveCard', payload: { name } } }),
  replaceCard: (prev, next) => ({ type: 'Deck', payload: { type: 'ReplaceCard', payload: { prev, new: next } } }),
  resetDeck: () => ({ type: 'Deck', payload: { type: 'ResetDeck' } }), // unit variant: no payload
  chatGlobal: (text) => ({ type: 'Chat', payload: { type: 'Global', payload: { text } } }),
  chatPrivate: (to, text) => ({ type: 'Chat', payload: { type: 'Private', payload: { to, text } } }),
  joinQueue: (team_mode) => ({ type: 'Matchmaking', payload: { type: 'JoinQueue', payload: { team_mode } } }),
  leaveQueue: () => ({ type: 'Matchmaking', payload: { type: 'LeaveQueue', payload: {} } }),
  game: (type, payload = {}) => ({ type: 'Game', payload: { type, payload } }),
};

const TEMPLATES = {
  'Deck › AddCard': Msg.addCard('Fireball'),
  'Deck › RemoveCard': Msg.removeCard('Fireball'),
  'Deck › ReplaceCard': Msg.replaceCard('Fireball', 'Archer'),
  'Deck › ResetDeck': Msg.resetDeck(),
  'Matchmaking › JoinQueue Solo': Msg.joinQueue('Solo'),
  'Matchmaking › JoinQueue Duo': Msg.joinQueue('Duo'),
  'Matchmaking › LeaveQueue': Msg.leaveQueue(),
  'Game › ChoseElement': Msg.game('ChoseElement', { element: 'Fire' }),
  'Game › PlayCard': Msg.game('PlayCard', { card: 'Archer', x: 10, y: 10 }),
  'Game › Surrender': Msg.game('Surrender'),
  'Game › RequestAlliance': Msg.game('RequestAlliance', { to_player: 'bob' }),
  'Game › AcceptAlliance': Msg.game('AcceptAlliance', { from_player: 'bob' }),
  'Game › RejectAlliance': Msg.game('RejectAlliance', { from_player: 'bob' }),
  'Game › BreakAlliance': Msg.game('BreakAlliance', { with_player: 'bob' }),
  'Chat › Global': Msg.chatGlobal('hello'),
  'Chat › Private': Msg.chatPrivate('bob', 'hello'),
  'Invalide › champ en trop (deny_unknown_fields)': { type: 'Deck', payload: { type: 'AddCard', payload: { name: 'Fireball', extra: 1 } } },
  'Invalide › ResetDeck avec payload': { type: 'Deck', payload: { type: 'ResetDeck', payload: {} } },
  'Invalide › type inconnu': { type: 'Nope', payload: {} },
};

// ===========================================================================
// helpers
// ===========================================================================

const $ = (sel, root = document) => root.querySelector(sel);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function esc(value) {
  return String(value).replace(/[&<>"']/g, (c) => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
  })[c]);
}

function timestamp() {
  const d = new Date();
  return d.toTimeString().slice(0, 8) + '.' + String(d.getMilliseconds()).padStart(3, '0');
}

/** "Game › Snapshot" from {type: "Game", payload: {type: "Snapshot", ...}} */
function typePath(obj) {
  const parts = [];
  while (obj && typeof obj === 'object' && typeof obj.type === 'string') {
    parts.push(obj.type);
    obj = obj.payload;
  }
  return parts.join(' › ');
}

/** hexx serializes Hex as {x, y} (or [x, y] in some versions) */
function hexXY(hex) {
  return Array.isArray(hex) ? { x: hex[0], y: hex[1] } : { x: hex.x, y: hex.y };
}

/** engine/src/map/coords.rs: odd-r offset hex -> world position of its center */
function hexToWorld(x, y) {
  return { x: SQRT3 * (x + 0.5 * (y & 1)), y: 1.5 * y };
}

/** engine/src/map/coords.rs: world position -> odd-r offset hex */
function worldToHex(px, py) {
  const q = SQRT3 / 3 * px - py / 3;
  const r = 2 / 3 * py;
  const s = -q - r;
  let rq = Math.round(q), rr = Math.round(r);
  const rs = Math.round(s);
  const dq = Math.abs(rq - q), dr = Math.abs(rr - r), ds = Math.abs(rs - s);
  if (dq > dr && dq > ds) rq = -rr - rs;
  else if (dr > ds) rr = -rq - rs;
  const row = rr;
  const col = rq + (row - (row & 1)) / 2;
  return { x: col, y: row };
}

function elementChip(element) {
  return element ? `<span class="chip el-${esc(element)}">${esc(element)}</span>` : '<span class="muted">—</span>';
}

// ===========================================================================
// JWT: same token as admin-server/src/game_token.rs, signed in the browser
// ===========================================================================

function b64url(bytes) {
  let s = '';
  for (const b of bytes) s += String.fromCharCode(b);
  return btoa(s).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

async function importPrivateKey(pem) {
  const body = pem.replace(/-----[^-]+-----/g, '').replace(/\s+/g, '');
  const der = Uint8Array.from(atob(body), (c) => c.charCodeAt(0));
  return crypto.subtle.importKey('pkcs8', der, { name: 'Ed25519' }, false, ['sign']);
}

async function makeToken(key, name) {
  const enc = new TextEncoder();
  const header = { alg: 'EdDSA', typ: 'JWT' };
  const claims = { sub: `test-${name}`, name, exp: Math.floor(Date.now() / 1000) + 3600 };
  const input = b64url(enc.encode(JSON.stringify(header))) + '.' + b64url(enc.encode(JSON.stringify(claims)));
  const sig = await crypto.subtle.sign({ name: 'Ed25519' }, key, enc.encode(input));
  return input + '.' + b64url(new Uint8Array(sig));
}

// ===========================================================================
// global state
// ===========================================================================

const app = {
  settings: loadSettings(),
  clients: [],
  cards: [],               // catalog from cards.json
  cardsByName: new Map(),
  key: null,               // CryptoKey or null
};

function loadSettings() {
  try {
    return JSON.parse(localStorage.getItem(STORAGE_KEY)) || {};
  } catch {
    return {};
  }
}

function saveSettings() {
  app.settings.names = app.clients.map((c) => c.name());
  localStorage.setItem(STORAGE_KEY, JSON.stringify(app.settings));
}

function cardInfo(name) {
  return app.cardsByName.get(name);
}

function cardLabel(name, extra = '') {
  const c = cardInfo(name);
  if (!c) return `<span class="card unknown ${extra}" data-card="${esc(name)}" title="absente du catalogue">${esc(name)}</span>`;
  const kind = c.card_type?.type ?? '';
  const specs = c.card_type?.specs ? Object.entries(c.card_type.specs).map(([k, v]) => `${k} ${v}`).join(', ') : '';
  return `<span class="card ${extra}" data-card="${esc(name)}" title="${esc(`${kind} · ${c.rarity} · ${specs}`)}">`
    + `<span class="cost">${esc(c.cost)}</span>${esc(name)}<span class="kind">${esc(kind)}</span></span>`;
}

// ===========================================================================
// deck model: same rules and same error strings as server/src/lobby/deck.rs
// and the gate in server/src/lobby/mod.rs
// ===========================================================================

/**
 * returns {error} or {deck} for a deck command applied to `deck`.
 * `known(name)` returns true/false, or null when the catalog is not loaded
 */
function predictDeck(deck, cmd, locked, known) {
  if (locked) return { error: "can't edit deck while in queue or in game" };
  const unknown = (n) => known(n) === false;
  switch (cmd.type) {
    case 'AddCard': {
      const { name } = cmd.payload;
      if (unknown(name)) return { error: `unknown card ${name}` };
      if (deck.length === DECK_SIZE) return { error: 'deck is already full' };
      if (deck.includes(name)) return { error: `${name} already in deck` };
      return { deck: [...deck, name] };
    }
    case 'RemoveCard': {
      const { name } = cmd.payload;
      if (unknown(name)) return { error: `unknown card ${name}` };
      if (deck.length === 0) return { error: 'deck is empty' };
      if (!deck.includes(name)) return { error: `${name} not in deck` };
      return { deck: deck.filter((c) => c !== name) };
    }
    case 'ReplaceCard': {
      const { prev, new: next } = cmd.payload;
      if (unknown(prev)) return { error: `unknown card ${prev}` };
      if (unknown(next)) return { error: `unknown card ${next}` };
      if (deck.length === 0) return { error: 'deck is empty' };
      if (!deck.includes(prev)) return { error: `${prev} is not in deck` };
      if (deck.includes(next)) return { error: `${next} already in deck` };
      return { deck: [...deck.filter((c) => c !== prev), next] };
    }
    case 'ResetDeck':
      return { deck: [] };
    default:
      return { error: `commande de deck inconnue ${cmd.type}` };
  }
}

function describeDeckCmd(cmd) {
  const p = cmd.payload || {};
  switch (cmd.type) {
    case 'AddCard': return `AddCard ${p.name}`;
    case 'RemoveCard': return `RemoveCard ${p.name}`;
    case 'ReplaceCard': return `ReplaceCard ${p.prev} → ${p.new}`;
    default: return cmd.type;
  }
}

// ===========================================================================
// one client = one WebSocket connection = one column
// ===========================================================================

class Client {
  constructor(name) {
    this.el = $('#client-template').content.firstElementChild.cloneNode(true);
    this.q = (sel) => $(sel, this.el);
    this.q('.name').value = name;
    this.ws = null;
    this.inQueue = false;
    this.game = null;
    this.deck = [];             // what the server should have
    this.deckChecks = [];       // sent deck commands waiting for / with a verdict
    this.waiters = [];          // scenario waiters on incoming messages
    this.mapScale = 0;
    this.selectedCard = null;
    this.bind();
    this.fillTemplates();
    this.render();
    setInterval(() => this.tickUi(), 500);
  }

  name() { return this.q('.name').value.trim(); }
  isOpen() { return this.ws && this.ws.readyState === WebSocket.OPEN; }

  // ------------------------------------------------------------------ ui wiring

  bind() {
    this.el.addEventListener('click', (e) => {
      const card = e.target.closest('.card');
      if (card) return this.onCardClick(card);
      const btn = e.target.closest('button[data-action]');
      if (btn) this.onAction(btn.dataset.action, btn);
    });
    this.q('.name').addEventListener('change', saveSettings);
    this.q('.error-bar').addEventListener('click', () => this.q('.error-bar').classList.remove('show'));
    this.q('.template').addEventListener('change', (e) => {
      const tpl = TEMPLATES[e.target.value];
      if (tpl) this.q('.raw-input').value = JSON.stringify(tpl, null, 2);
    });
    this.q('.raw-input').addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) this.onAction('raw-send');
    });
    this.q('.chat-global').addEventListener('keydown', (e) => { if (e.key === 'Enter') this.onAction('send-global'); });
    this.q('.chat-private').addEventListener('keydown', (e) => { if (e.key === 'Enter') this.onAction('send-private'); });
    this.q('.card-name').addEventListener('keydown', (e) => { if (e.key === 'Enter') this.onAction('deck-add'); });
    const canvas = this.q('.map');
    canvas.addEventListener('mousemove', (e) => this.onMapHover(e));
    canvas.addEventListener('click', (e) => this.onMapClick(e));
  }

  fillTemplates() {
    const sel = this.q('.template');
    sel.innerHTML = '<option value="">— modèle —</option>'
      + Object.keys(TEMPLATES).map((k) => `<option>${esc(k)}</option>`).join('');
  }

  onCardClick(cardEl) {
    const name = cardEl.dataset.card;
    const zone = cardEl.parentElement;
    if (zone.classList.contains('catalog')) this.deckCommand(Msg.addCard(name).payload);
    else if (zone.classList.contains('deck-cards')) this.deckCommand(Msg.removeCard(name).payload);
    else if (zone.classList.contains('hand')) {
      this.selectedCard = this.selectedCard === name ? null : name;
      this.q('.play-card').value = this.selectedCard || '';
      this.renderGame();
    }
  }

  onAction(action, btn) {
    const val = (sel) => this.q(sel).value.trim();
    switch (action) {
      case 'connect': return this.isOpen() || this.ws ? this.disconnect() : this.connect();
      case 'remove': return removeClient(this);
      case 'deck-add': return val('.card-name') && this.deckCommand(Msg.addCard(val('.card-name')).payload);
      case 'deck-remove': return val('.card-name') && this.deckCommand(Msg.removeCard(val('.card-name')).payload);
      case 'deck-replace': return this.deckCommand(Msg.replaceCard(val('.replace-prev'), val('.replace-new')).payload);
      case 'deck-reset': return this.deckCommand(Msg.resetDeck().payload);
      case 'deck-default': return this.defaultDeck();
      case 'deck-scenario': return this.runScenario();
      case 'join': return this.send(Msg.joinQueue(btn.dataset.mode));
      case 'leave-queue': return this.send(Msg.leaveQueue());
      case 'resync':
        return this.game?.element
          ? this.send(Msg.game('ChoseElement', { element: this.game.element }))
          : this.showError('choisis d\'abord un élément');
      case 'surrender': return this.send(Msg.game('Surrender'));
      case 'back-lobby': this.game = null; return this.render();
      case 'zoom': this.mapScale = (this.mapScale + 1) % MAP_SCALES.length; return this.drawMap();
      case 'play-manual': {
        const x = parseFloat(val('.play-x')), y = parseFloat(val('.play-y'));
        if (!val('.play-card') || Number.isNaN(x) || Number.isNaN(y)) return this.showError('carte, x et y requis');
        return this.send(Msg.game('PlayCard', { card: val('.play-card'), x, y }));
      }
      case 'element': return this.send(Msg.game('ChoseElement', { element: btn.dataset.element }));
      case 'alliance':
        return this.send(Msg.game(btn.dataset.cmd, { [ALLIANCE_FIELD[btn.dataset.cmd]]: btn.dataset.player }));
      case 'send-global': {
        const text = this.q('.chat-global').value;
        if (text && this.send(Msg.chatGlobal(text))) {
          this.addChat('global', `moi → tous`, text);
          this.q('.chat-global').value = '';
        }
        return;
      }
      case 'send-private': {
        const to = val('.chat-to'), text = this.q('.chat-private').value;
        if (to && text && this.send(Msg.chatPrivate(to, text))) {
          this.addChat('private', `moi → ${to}`, text);
          this.q('.chat-private').value = '';
        }
        return;
      }
      case 'clear-log': this.q('.log').innerHTML = ''; return;
      case 'raw-send': return this.sendText(this.q('.raw-input').value);
    }
  }

  // ------------------------------------------------------------------ connection

  async connect() {
    const name = this.name();
    if (!name) return this.showError('nom requis');
    saveSettings();
    let token = this.q('.manual-token').value.trim();
    if (!token) {
      if (!app.key) return this.showError('aucune clé privée chargée (Réglages) et aucun token manuel');
      try {
        token = await makeToken(app.key, name);
      } catch (err) {
        return this.showError(`signature du token impossible : ${err.message}`);
      }
    }
    const url = `${app.settings.url}?token=${encodeURIComponent(token)}`;
    this.log('info', `connexion à ${app.settings.url} en tant que ${name}`);
    this.q('.close-info').classList.remove('show');
    const ws = new WebSocket(url);
    this.ws = ws;
    let opened = false;
    ws.onopen = () => {
      opened = true;
      this.log('info', 'connecté');
      this.render();
    };
    ws.onmessage = (e) => this.onMessage(e.data);
    ws.onclose = (e) => {
      if (this.ws !== ws) return;
      this.ws = null;
      this.inQueue = false;
      let why = `fermé (code ${e.code}${e.reason ? `, ${e.reason}` : ''})`;
      if (e.code === 4001) why = 'refusé : ce nom est déjà connecté (4001)';
      else if (!opened) why = 'connexion refusée : token invalide/expiré (401), mauvaise URL ou serveur éteint';
      this.log('err', why);
      const info = this.q('.close-info');
      info.textContent = why;
      info.classList.add('show');
      this.render();
    };
    this.render();
  }

  disconnect() {
    if (this.ws) this.ws.close(1000);
  }

  send(obj) {
    return this.sendText(JSON.stringify(obj));
  }

  sendText(text) {
    if (!this.isOpen()) {
      this.showError('non connecté');
      return false;
    }
    this.ws.send(text);
    this.log('out', text);
    return true;
  }

  // ------------------------------------------------------------------ deck

  deckLocked() {
    return this.inQueue || !!this.game;
  }

  /** sends a DeckMsg, predicts its result and waits for the server verdict */
  deckCommand(cmd) {
    const known = (n) => (app.cards.length ? app.cardsByName.has(n) : null);
    const prediction = predictDeck(this.deck, cmd, this.deckLocked(), known);
    if (!this.send({ type: 'Deck', payload: cmd })) return null;
    const check = {
      label: describeDeckCmd(cmd),
      expected: prediction.error ?? null,
      nextDeck: prediction.deck ?? null,
      prevDeck: this.deck,
      status: 'pending',
      got: null,
    };
    if (prediction.deck) this.deck = prediction.deck; // optimistic
    this.deckChecks.push(check);
    check.timer = setTimeout(() => this.resolveCheck(check, null), NO_ERROR_WINDOW_MS);
    this.renderDeck();
    return check;
  }

  /** called with the server error (or null after the silence window) */
  resolveCheck(check, error) {
    if (check.status !== 'pending') return;
    clearTimeout(check.timer);
    check.got = error;
    check.status = error === check.expected ? 'pass' : 'fail';
    if (error && !check.expected) {
      // the server refused something we thought valid: rebuild the deck without it
      this.deck = check.prevDeck;
      this.replayPendingChecks(check);
    }
    this.renderDeck();
  }

  replayPendingChecks(after) {
    const idx = this.deckChecks.indexOf(after);
    for (const c of this.deckChecks.slice(idx + 1)) {
      if (c.status === 'fail' && c.got) continue;
      if (c.nextDeck) this.deck = c.nextDeck;
    }
  }

  /** errors from the lobby arrive in the order the commands were sent */
  matchDeckError(message) {
    const pending = this.deckChecks.filter((c) => c.status === 'pending');
    if (!pending.length) return false;
    const match = pending.find((c) => c.expected === message);
    if (match) {
      // every earlier pending command got no error, so it was accepted
      for (const c of pending) {
        if (c === match) break;
        this.resolveCheck(c, null);
      }
      this.resolveCheck(match, message);
      return true;
    }
    // unexpected: only deck-like errors (or the rate limit) can belong to a deck command
    if (!DECK_ERROR_RE.test(message)) return false;
    // blame the oldest command that we thought valid
    const blamed = pending.find((c) => !c.expected) || pending[0];
    this.resolveCheck(blamed, message);
    return true;
  }

  async defaultDeck() {
    if (app.cards.length < DECK_SIZE) return this.showError(`catalogue chargé avec moins de ${DECK_SIZE} cartes`);
    this.deckCommand(Msg.resetDeck().payload);
    for (const c of app.cards.slice(0, DECK_SIZE)) this.deckCommand(Msg.addCard(c.name).payload);
  }

  // ------------------------------------------------------------------ deck scenario

  /** waits for an incoming message matching `pred`, or null after `ms` */
  waitFor(pred, ms) {
    return new Promise((resolve) => {
      const w = { pred, resolve };
      w.timer = setTimeout(() => {
        this.waiters = this.waiters.filter((x) => x !== w);
        resolve(null);
      }, ms);
      this.waiters.push(w);
    });
  }

  async runScenario() {
    if (!this.isOpen()) return this.showError('non connecté');
    if (this.game) return this.showError('pas en partie : le deck est verrouillé');
    if (app.cards.length < DECK_SIZE + 1) return this.showError(`il faut au moins ${DECK_SIZE + 1} cartes dans le catalogue`);
    if (this.inQueue) {
      this.send(Msg.leaveQueue());
      await sleep(200);
    }
    const c = app.cards.map((x) => x.name);
    const fake = 'CarteQuiNExistePas';
    const out = this.q('.scenario');
    const rows = [];
    const render = (summary = '') => {
      out.innerHTML = '<table>' + rows.map((r) =>
        `<tr><td class="${r.cls}">${r.icon}</td><td>${esc(r.label)}<br><span class="muted">attendu : ${esc(r.expect)}${r.got !== undefined ? ` · reçu : ${esc(r.got)}` : ''}</span></td></tr>`
      ).join('') + '</table>' + summary;
    };

    // expect: {error: '...'} | {errorPrefix: '...'} | {ok: true} | {event: 'Matchmaking › Joined'}
    const step = async (label, msg, expect) => {
      const row = { label, icon: '…', cls: 'pending', expect: expect.error ?? (expect.errorPrefix ? `${expect.errorPrefix}…` : expect.event ?? 'aucune erreur') };
      rows.push(row);
      render();
      const isErr = (m) => typePath(m) === 'Error';
      let wait;
      if (expect.event) wait = this.waitFor((m) => isErr(m) || typePath(m) === expect.event, 1000);
      else wait = this.waitFor(isErr, expect.ok ? NO_ERROR_WINDOW_MS : 1000);
      if (typeof msg === 'string') this.sendText(msg);
      else if (msg.type === 'Deck') this.deckCommand(msg.payload);
      else this.send(msg);
      const got = await wait;
      const gotText = got ? (isErr(got) ? got.payload.message : typePath(got)) : 'rien';
      let pass;
      if (expect.ok) pass = !got;
      else if (expect.error) pass = got && isErr(got) && got.payload.message === expect.error;
      else if (expect.errorPrefix) pass = got && isErr(got) && got.payload.message.startsWith(expect.errorPrefix);
      else pass = got && typePath(got) === expect.event;
      Object.assign(row, { icon: pass ? '✓' : '✗', cls: pass ? 'pass' : 'fail', got: gotText });
      render();
      await sleep(40); // stay far below the rate limit (30 msg/s)
      return pass;
    };

    const full = `deck must contain ${DECK_SIZE} cards`;
    await step('ResetDeck', Msg.resetDeck(), { ok: true });
    await step(`RemoveCard ${c[0]} sur deck vide`, Msg.removeCard(c[0]), { error: 'deck is empty' });
    await step(`ReplaceCard ${c[0]} → ${c[1]} sur deck vide`, Msg.replaceCard(c[0], c[1]), { error: 'deck is empty' });
    await step('AddCard carte inexistante', Msg.addCard(fake), { error: `unknown card ${fake}` });
    await step('RemoveCard carte inexistante', Msg.removeCard(fake), { error: `unknown card ${fake}` });
    await step('JoinQueue avec un deck vide', Msg.joinQueue('Solo'), { error: full });
    await step(`AddCard ${c[0]}`, Msg.addCard(c[0]), { ok: true });
    await step(`AddCard ${c[0]} en double`, Msg.addCard(c[0]), { error: `${c[0]} already in deck` });
    await step(`RemoveCard ${c[1]} absente du deck`, Msg.removeCard(c[1]), { error: `${c[1]} not in deck` });
    await step(`ReplaceCard ${c[1]} (absente) → ${c[2]}`, Msg.replaceCard(c[1], c[2]), { error: `${c[1]} is not in deck` });
    await step(`ReplaceCard ${c[0]} → ${c[0]} (déjà dans le deck)`, Msg.replaceCard(c[0], c[0]), { error: `${c[0]} already in deck` });
    await step(`ReplaceCard ${c[0]} → carte inexistante`, Msg.replaceCard(c[0], fake), { error: `unknown card ${fake}` });
    for (let i = 1; i < DECK_SIZE - 1; i++) await step(`AddCard ${c[i]}`, Msg.addCard(c[i]), { ok: true });
    await step(`JoinQueue avec ${DECK_SIZE - 1} cartes`, Msg.joinQueue('Solo'), { error: full });
    await step(`AddCard ${c[DECK_SIZE - 1]} (10e carte)`, Msg.addCard(c[DECK_SIZE - 1]), { ok: true });
    await step(`AddCard ${c[DECK_SIZE]} sur deck plein`, Msg.addCard(c[DECK_SIZE]), { error: 'deck is already full' });
    await step(`ReplaceCard ${c[0]} → ${c[DECK_SIZE]} sur deck plein`, Msg.replaceCard(c[0], c[DECK_SIZE]), { ok: true });
    await step(`RemoveCard ${c[DECK_SIZE]}`, Msg.removeCard(c[DECK_SIZE]), { ok: true });
    await step(`AddCard ${c[0]}`, Msg.addCard(c[0]), { ok: true });
    await step('Deck avec champ en trop', JSON.stringify({ type: 'Deck', payload: { type: 'AddCard', payload: { name: c[0], extra: 1 } } }), { errorPrefix: 'invalid command' });
    await step('JoinQueue Solo avec deck complet', Msg.joinQueue('Solo'), { event: 'Matchmaking › Joined' });
    await step(`AddCard pendant la file d'attente`, Msg.addCard(c[DECK_SIZE]), { error: "can't edit deck while in queue or in game" });
    await step('ResetDeck pendant la file d\'attente', Msg.resetDeck(), { error: "can't edit deck while in queue or in game" });
    await step('LeaveQueue', Msg.leaveQueue(), { event: 'Matchmaking › Left' });

    const passed = rows.filter((r) => r.cls === 'pass').length;
    render(`<p class="summary ${passed === rows.length ? 'pass' : 'fail'}">${passed}/${rows.length} vérifications OK · deck final : ${esc(this.deck.join(', '))}</p>`);
  }

  // ------------------------------------------------------------------ incoming

  onMessage(text) {
    let msg;
    try {
      msg = JSON.parse(text);
    } catch {
      this.log('err', `JSON invalide reçu : ${text}`);
      return;
    }
    const path = typePath(msg);
    this.log(path === 'Error' || path === 'Game › Error' ? 'err' : 'in', text);

    for (const w of [...this.waiters]) {
      if (w.pred(msg)) {
        clearTimeout(w.timer);
        this.waiters = this.waiters.filter((x) => x !== w);
        w.resolve(msg);
        break;
      }
    }

    switch (msg.type) {
      case 'Error': return this.onServerError(msg.payload.message);
      case 'Chat': return this.onChat(msg.payload);
      case 'Matchmaking': return this.onMatchmaking(msg.payload);
      case 'Game': return this.onGame(msg.payload);
      default: this.log('err', `type de message inconnu : ${msg.type}`);
    }
  }

  onServerError(message) {
    const deckRelated = this.matchDeckError(message);
    if (message === 'not in game' && this.game) {
      this.game = null;
      this.render();
    }
    if (!deckRelated) this.showError(message);
  }

  onChat(ev) {
    const p = ev.payload;
    this.addChat(ev.type === 'Private' ? 'private' : 'global', ev.type === 'Private' ? `${p.from} → moi` : p.from, p.text);
  }

  onMatchmaking(ev) {
    switch (ev.type) {
      case 'Joined': this.inQueue = true; break;
      case 'Left': this.inQueue = false; break;
      case 'MatchFound':
        this.inQueue = false;
        this.startGame(ev.payload);
        break;
    }
    this.render();
  }

  startGame({ teammates = [], opponents = [] } = {}) {
    this.game = {
      startedAt: Date.now(),
      players: new Map([
        ...teammates.map((n) => [n, { name: n, side: 'allié', element: null }]),
        ...opponents.map((n) => [n, { name: n, side: 'adversaire', element: null }]),
      ]),
      element: null,
      elixir: STARTING_ELIXIR,
      elixirAt: Date.now(),
      hand: null,          // unknown until the first NewHand
      handAt: Date.now(),
      invitations: new Set(),
      alliances: new Set(),
      map: null,
      played: [],          // CardPlayed events
      hover: null,
      snapshotAt: null,
    };
  }

  onGame(ev) {
    if (!this.game) this.startGame(); // reconnection: no MatchFound, only a Snapshot
    const g = this.game;
    const p = ev.payload || {};
    const me = this.name();
    switch (ev.type) {
      case 'Error':
        this.showError(p.message);
        break;
      case 'ElementChosen':
        if (p.player === me) g.element = p.element;
        else this.player(p.player).element = p.element;
        break;
      case 'Snapshot':
        g.element = p.element;
        g.elixir = p.elixir;
        g.elixirAt = Date.now();
        g.snapshotAt = Date.now();
        for (const s of p.teammates || []) Object.assign(this.player(s.name, 'allié'), { element: s.element, side: 'allié' });
        for (const s of p.opponents || []) Object.assign(this.player(s.name, 'adversaire'), { element: s.element, side: 'adversaire' });
        g.invitations = new Set(p.invitations || []);
        g.alliances = new Set(p.alliances || []);
        if (p.map) g.map = p.map;
        break;
      case 'AllianceRequest': g.invitations.add(p.from); break;
      case 'AllianceAccepted': g.alliances.add(p.with); break;
      case 'AllianceRejected': this.log('info', `${p.with} a refusé l'alliance`); break;
      case 'AllianceBroke': g.alliances.delete(p.from); break;
      case 'CardPlayed':
        g.played.push({ ...p, at: Date.now() });
        if (p.player === me) {
          // mirror of Deck::cycle + elixir cost
          if (g.hand) g.hand = g.hand.filter((c) => c !== p.card);
          const cost = cardInfo(p.card)?.cost ?? 0;
          g.elixir = Math.max(0, this.estimatedElixir() - cost);
          g.elixirAt = Date.now();
        }
        break;
      case 'NewHand':
        g.hand = p.cards;
        g.handAt = Date.now();
        break;
      case 'SpecialGameEvent': {
        const s = ev.payload;
        this.log('info', `événement spécial : ${typePath(s)}${s.payload !== undefined ? ` (${s.payload})` : ''}`);
        break;
      }
      default:
        this.log('err', `événement de jeu inconnu : ${ev.type}`);
    }
    this.render();
  }

  player(name, side = '?') {
    const players = this.game.players;
    if (!players.has(name)) players.set(name, { name, side, element: null });
    return players.get(name);
  }

  /** elixir regenerates +1/s server side, capped at 10; snapshots are rare, so we estimate */
  estimatedElixir() {
    const g = this.game;
    if (!g) return 0;
    if (!g.element) return g.elixir;
    return Math.min(MAX_ELIXIR, g.elixir + Math.floor((Date.now() - g.elixirAt) / 1000));
  }

  // ------------------------------------------------------------------ map

  mapGeometry() {
    const m = this.game?.map;
    if (!m) return null;
    const s = MAP_SCALES[this.mapScale];
    const pad = s * 1.2;
    const w = (SQRT3 * (m.width + 0.5)) * s + pad * 2;
    const h = (1.5 * (m.height - 1) + 2) * s + pad * 2;
    return { s, pad, w, h };
  }

  eventToWorld(e) {
    const geo = this.mapGeometry();
    if (!geo) return null;
    const rect = this.q('.map').getBoundingClientRect();
    const x = (e.clientX - rect.left - geo.pad) / geo.s;
    const y = (e.clientY - rect.top - geo.pad) / geo.s;
    return { x: Math.round(x * 100) / 100, y: Math.round(y * 100) / 100 };
  }

  onMapHover(e) {
    const w = this.eventToWorld(e);
    if (!w || !this.game) return;
    const h = worldToHex(w.x, w.y);
    const cell = this.game.map.cells.find(([hex]) => {
      const c = hexXY(hex);
      return c.x === h.x && c.y === h.y;
    });
    const info = cell ? `${cell[1].terrain}, ${cell[1].kind}` : 'hors carte';
    this.q('.map-info').textContent = `monde (${w.x}, ${w.y}) · hex (${h.x}, ${h.y}) · ${info}`
      + (this.selectedCard ? ` · clic = PlayCard ${this.selectedCard}` : ' · sélectionne une carte de la main pour jouer');
  }

  onMapClick(e) {
    const w = this.eventToWorld(e);
    if (!w) return;
    this.q('.play-x').value = w.x;
    this.q('.play-y').value = w.y;
    const card = this.selectedCard || this.q('.play-card').value.trim();
    if (!card) return this.showError('sélectionne d\'abord une carte');
    this.send(Msg.game('PlayCard', { card, x: w.x, y: w.y }));
  }

  drawMap() {
    const canvas = this.q('.map');
    const geo = this.mapGeometry();
    const g = this.game;
    if (!geo) {
      canvas.width = 0;
      canvas.height = 0;
      this.q('.legend').innerHTML = '';
      return;
    }
    const { s, pad, w, h } = geo;
    canvas.width = w;
    canvas.height = h;
    const ctx = canvas.getContext('2d');
    ctx.clearRect(0, 0, w, h);
    const toPx = (wx, wy) => [wx * s + pad, wy * s + pad];
    const hexPath = (cx, cy, r) => {
      ctx.beginPath();
      for (let i = 0; i < 6; i++) {
        const a = Math.PI / 180 * (60 * i - 30); // pointy top
        const x = cx + r * Math.cos(a), y = cy + r * Math.sin(a);
        if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
      }
      ctx.closePath();
    };
    for (const [hex, cell] of g.map.cells) {
      const { x, y } = hexXY(hex);
      const c = hexToWorld(x, y);
      const [px, py] = toPx(c.x, c.y);
      hexPath(px, py, s);
      ctx.fillStyle = TERRAIN_COLORS[cell.terrain] || '#444';
      ctx.fill();
      if (cell.kind !== 'Basic') {
        ctx.fillStyle = 'rgba(255,255,255,.35)';
        ctx.fill();
      }
    }
    for (const base of g.map.bases || []) {
      const { x, y } = hexXY(base);
      const c = hexToWorld(x, y);
      const [px, py] = toPx(c.x, c.y);
      hexPath(px, py, s * 0.95);
      ctx.lineWidth = 2;
      ctx.strokeStyle = '#ff3030';
      ctx.stroke();
    }
    const me = this.name();
    for (const p of g.played) {
      const [px, py] = toPx(p.x, p.y);
      ctx.beginPath();
      ctx.arc(px, py, Math.max(3, s * 0.35), 0, Math.PI * 2);
      ctx.fillStyle = p.player === me ? '#ffe14d' : (this.game.players.get(p.player)?.side === 'allié' ? '#4dd2ff' : '#ff4dd2');
      ctx.fill();
      ctx.strokeStyle = '#000';
      ctx.lineWidth = 1;
      ctx.stroke();
    }
    this.q('.legend').innerHTML = Object.entries(TERRAIN_COLORS)
      .map(([t, col]) => `<span><i style="background:${col}"></i>${t}</span>`).join('')
      + '<span><i style="border:2px solid #ff3030"></i>base</span>'
      + '<span><i style="background:#ffe14d;border-radius:50%"></i>mes cartes</span>'
      + '<span><i style="background:#4dd2ff;border-radius:50%"></i>alliés</span>'
      + '<span><i style="background:#ff4dd2;border-radius:50%"></i>adversaires</span>';
  }

  // ------------------------------------------------------------------ rendering

  render() {
    const connected = this.isOpen();
    this.el.classList.toggle('connected', connected);
    this.el.classList.toggle('in-game', connected && !!this.game);
    const badge = this.q('.badge');
    badge.className = 'badge';
    if (this.ws && !connected) { badge.textContent = 'connexion…'; badge.classList.add('connecting'); }
    else if (!connected) badge.textContent = 'déconnecté';
    else if (this.game) { badge.textContent = 'en partie'; badge.classList.add('game'); }
    else if (this.inQueue) { badge.textContent = 'en file'; badge.classList.add('queue'); }
    else { badge.textContent = 'lobby'; badge.classList.add('open'); }
    const btn = this.q('[data-action=connect]');
    btn.textContent = this.ws ? 'Déconnecter' : 'Connecter';
    btn.classList.toggle('primary', !this.ws);
    this.q('.name').disabled = !!this.ws;
    this.q('.queue-status').textContent = this.inQueue ? 'en file d\'attente : le deck est verrouillé' : '';
    this.renderDeck();
    this.renderGame();
  }

  renderDeck() {
    const count = this.q('.deck-count');
    count.textContent = `${this.deck.length}/${DECK_SIZE}${this.deckLocked() ? ' · verrouillé' : ''}`;
    count.classList.toggle('full', this.deck.length === DECK_SIZE);
    this.q('.deck-cards').innerHTML = this.deck.map((n) => cardLabel(n)).join('');
    const catalog = this.q('.catalog');
    catalog.classList.toggle('empty', !app.cards.length);
    catalog.innerHTML = app.cards.map((c) => cardLabel(c.name, this.deck.includes(c.name) ? 'in-deck' : '')).join('');
    const icons = { pending: '…', pass: '✓', fail: '✗' };
    this.q('.deck-checks').innerHTML = this.deckChecks.slice(-40).map((c) => {
      const exp = c.expected ? `erreur « ${c.expected} »` : 'accepté';
      const got = c.status === 'pending' ? '' : (c.got ? ` · reçu « ${c.got} »` : ' · reçu : rien (accepté)');
      return `<li class="${c.status}">${icons[c.status]} ${esc(c.label)} <span class="muted">attendu ${esc(exp)}${esc(got)}</span></li>`;
    }).join('');
    const list = this.q('.deck-checks');
    list.scrollTop = list.scrollHeight;
  }

  renderGame() {
    const g = this.game;
    if (!g) return;
    this.q('.elements').innerHTML = ELEMENTS.map((el) =>
      `<button data-action="element" data-element="${el}" class="${g.element === el ? 'active' : ''}">${el}</button>`
    ).join('');
    this.q('.snapshot-info').textContent = g.element
      ? (g.snapshotAt ? `dernier Snapshot il y a ${Math.round((Date.now() - g.snapshotAt) / 1000)} s` : '')
      : 'aucun élément choisi : le serveur ignore les autres commandes de jeu sans répondre';

    const elixir = this.estimatedElixir();
    this.q('.elixir').innerHTML = Array.from({ length: MAX_ELIXIR }, (_, i) => `<span class="pip ${i < elixir ? 'on' : ''}"></span>`).join('')
      + ` <span class="muted">&nbsp;${elixir}/${MAX_ELIXIR} (estimé)</span>`;

    const hand = this.q('.hand');
    if (g.hand) {
      hand.innerHTML = g.hand.map((n) => cardLabel(n, n === this.selectedCard ? 'selected' : '')).join('')
        || '<span class="muted">main vide (toutes les cartes jouées)</span>';
    } else {
      // the server does not send the starting hand: let the player try any card of the deck
      hand.innerHTML = '<span class="muted small-text" style="width:100%">main inconnue : le serveur n\'envoie <code>NewHand</code> qu\'au premier rafraîchissement. '
        + 'Les cartes du deck sont proposées (le serveur répondra « not in your hand » si besoin) :</span>'
        + this.deck.map((n) => cardLabel(n, n === this.selectedCard ? 'selected' : '')).join('');
    }

    const rows = [...g.players.values()].map((p) => {
      const ally = g.alliances.has(p.name);
      const invited = g.invitations.has(p.name);
      const status = ally ? '<span class="pass">allié</span>' : invited ? '<span class="pending">invitation reçue</span>' : '<span class="muted">—</span>';
      const b = (cmd, label) => `<button data-action="alliance" data-cmd="${cmd}" data-player="${esc(p.name)}">${label}</button>`;
      const actions = ally ? b('BreakAlliance', 'rompre')
        : invited ? b('AcceptAlliance', 'accepter') + ' ' + b('RejectAlliance', 'refuser')
        : b('RequestAlliance', 'demander');
      return `<tr><td>${esc(p.name)}</td><td>${esc(p.side)}</td><td>${elementChip(p.element)}</td><td>${status}</td><td>${actions}</td></tr>`;
    });
    this.q('.players tbody').innerHTML = rows.join('') || '<tr><td colspan="5" class="muted">aucun autre joueur connu</td></tr>';
    this.drawMap();
  }

  tickUi() {
    const g = this.game;
    if (!g || !this.isOpen()) return;
    const secs = Math.floor((Date.now() - g.startedAt) / 1000);
    const next = HAND_REFRESH_SECS - (secs % HAND_REFRESH_SECS);
    this.q('.game-timer').textContent = `${Math.floor(secs / 60)}:${String(secs % 60).padStart(2, '0')} · nouvelle main dans ~${next} s`;
    // refresh the elixir bar only
    const elixir = this.estimatedElixir();
    this.q('.elixir').innerHTML = Array.from({ length: MAX_ELIXIR }, (_, i) => `<span class="pip ${i < elixir ? 'on' : ''}"></span>`).join('')
      + ` <span class="muted">&nbsp;${elixir}/${MAX_ELIXIR} (estimé)</span>`;
  }

  // ------------------------------------------------------------------ log & notices

  log(kind, text) {
    const log = this.q('.log');
    const atBottom = log.scrollHeight - log.scrollTop - log.clientHeight < 20;
    const line = document.createElement('div');
    line.className = `line ${kind}`;
    const arrow = { in: '←', out: '→', err: '!', info: '·' }[kind];
    line.innerHTML = `<span class="t">${timestamp()}</span> ${arrow} ${esc(text)}`;
    line.addEventListener('click', () => {
      try {
        const pretty = JSON.stringify(JSON.parse(text), null, 2);
        line.dataset.open = line.dataset.open ? '' : '1';
        line.innerHTML = `<span class="t">${timestamp()}</span> ${arrow} ${esc(line.dataset.open ? pretty : text)}`;
      } catch { /* not json */ }
    });
    log.appendChild(line);
    while (log.children.length > MAX_LOG) log.firstChild.remove();
    if (atBottom) log.scrollTop = log.scrollHeight;
  }

  addChat(kind, who, text) {
    const box = this.q('.chat-log');
    const line = document.createElement('div');
    line.className = kind;
    line.innerHTML = `<span class="t muted">${timestamp().slice(0, 8)}</span> <b>${esc(who)}</b> : ${esc(text)}`;
    box.appendChild(line);
    box.scrollTop = box.scrollHeight;
  }

  showError(message) {
    const bar = this.q('.error-bar');
    bar.textContent = message;
    bar.classList.add('show');
    clearTimeout(this.errorTimer);
    this.errorTimer = setTimeout(() => bar.classList.remove('show'), 6000);
  }
}

// ===========================================================================
// page setup
// ===========================================================================

function addClient(name) {
  const used = new Set(app.clients.map((c) => c.name()));
  const defaults = ['alice', 'bob', 'carol', 'dave', 'erin', 'frank'];
  name = name || defaults.find((n) => !used.has(n)) || `joueur${app.clients.length + 1}`;
  const client = new Client(name);
  app.clients.push(client);
  $('#clients').appendChild(client.el);
  saveSettings();
  return client;
}

function removeClient(client) {
  client.disconnect();
  client.el.remove();
  app.clients = app.clients.filter((c) => c !== client);
  saveSettings();
}

function setCards(cards, source) {
  app.cards = Array.isArray(cards) ? cards.filter((c) => c && typeof c.name === 'string') : [];
  app.cardsByName = new Map(app.cards.map((c) => [c.name, c]));
  $('#card-names').innerHTML = app.cards.map((c) => `<option value="${esc(c.name)}">`).join('');
  $('#cards-status').textContent = `${app.cards.length} cartes chargées depuis ${source}`;
  app.clients.forEach((c) => c.render());
}

async function loadCards() {
  try {
    const res = await fetch(CARDS_URL, { cache: 'no-store' });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    setCards(await res.json(), CARDS_URL);
  } catch (err) {
    $('#cards-status').textContent = `impossible de lire ${CARDS_URL} (${err.message}) : choisis cards.json à la main`;
    $('#settings').classList.add('open');
  }
}

async function setKey(pem, persist = true) {
  const status = $('#key-status');
  app.key = null;
  if (!pem.trim()) {
    status.textContent = 'aucune clé';
    return;
  }
  try {
    app.key = await importPrivateKey(pem);
    status.innerHTML = '<span class="pass">clé Ed25519 chargée</span>';
    if (persist) {
      app.settings.privateKey = pem;
      saveSettings();
    }
  } catch (err) {
    status.innerHTML = `<span class="fail">clé refusée : ${esc(err.message || err.name)} (attendu : PEM PKCS#8 Ed25519, navigateur récent)</span>`;
  }
}

function init() {
  const url = $('#url');
  url.value = app.settings.url || `ws://${location.hostname || 'localhost'}:4000/ws/game`;
  app.settings.url = url.value;
  url.addEventListener('change', () => { app.settings.url = url.value.trim(); saveSettings(); });

  $('#toggle-settings').addEventListener('click', () => $('#settings').classList.toggle('open'));
  const keyArea = $('#private-key');
  keyArea.value = app.settings.privateKey || '';
  keyArea.addEventListener('change', () => setKey(keyArea.value));
  $('#private-key-file').addEventListener('change', async (e) => {
    const file = e.target.files[0];
    if (!file) return;
    keyArea.value = await file.text();
    setKey(keyArea.value);
  });
  $('#cards-file').addEventListener('change', async (e) => {
    const file = e.target.files[0];
    if (!file) return;
    try {
      setCards(JSON.parse(await file.text()), file.name);
    } catch (err) {
      $('#cards-status').textContent = `JSON invalide : ${err.message}`;
    }
  });
  $('#cards-reload').addEventListener('click', loadCards);

  $('#add-client').addEventListener('click', () => addClient());
  $('#connect-all').addEventListener('click', () => app.clients.forEach((c) => !c.ws && c.connect()));
  $('#disconnect-all').addEventListener('click', () => app.clients.forEach((c) => c.disconnect()));
  $('#all-deck').addEventListener('click', () => app.clients.forEach((c) => c.isOpen() && c.defaultDeck()));
  $('#all-solo').addEventListener('click', () => app.clients.forEach((c) => c.isOpen() && c.send(Msg.joinQueue('Solo'))));
  $('#all-duo').addEventListener('click', () => app.clients.forEach((c) => c.isOpen() && c.send(Msg.joinQueue('Duo'))));
  $('#all-leave').addEventListener('click', () => app.clients.forEach((c) => c.isOpen() && c.send(Msg.leaveQueue())));

  const names = app.settings.names?.length ? app.settings.names : ['alice', 'bob'];
  names.forEach((n) => addClient(n));

  setKey(keyArea.value, false).then(() => {
    if (!app.key) $('#settings').classList.add('open');
  });
  loadCards();
}

init();
