// Integration test: runs against `wrangler dev` (local D1) at API_URL.
// Start it first:  WRANGLER_SEND_METRICS=false npx wrangler dev --port 8787
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';

const URL_ = process.env.API_URL ?? 'http://localhost:8787';
const KEY = process.env.TEAM_KEY ?? 'local-test-key';

async function sync(body, { key = KEY, origin } = {}) {
  const headers = { 'content-type': 'application/json' };
  if (key) headers['x-team-key'] = key;
  if (origin) headers.origin = origin;
  const r = await fetch(`${URL_}/sync`, { method: 'POST', headers, body: JSON.stringify(body) });
  return { status: r.status, headers: r.headers, json: await r.json() };
}

/** Pulls everything after `cursor`, following `more`. */
async function pullAll(device, cursor = 0) {
  const changes = [];
  for (;;) {
    const { json } = await sync({ cursor, device, changes: [] });
    changes.push(...json.changes);
    cursor = json.cursor;
    if (!json.more) return { cursor, changes };
  }
}

test('health answers without a key', async () => {
  const r = await fetch(`${URL_}/health`);
  assert.equal(r.status, 200);
  assert.deepEqual(await r.json(), { ok: true });
});

test('sync without the team key, or with a wrong one, is 401', async () => {
  assert.equal((await sync({ device: 'a' }, { key: null })).status, 401);
  assert.equal((await sync({ device: 'a' }, { key: 'wrong-key' })).status, 401);
});

test('a record written on one device reaches the other, and the newest updated_at wins', async () => {
  const id = randomUUID();
  const a = 'dev-a-' + id.slice(0, 8), b = 'dev-b-' + id.slice(0, 8);
  const start = (await pullAll(b)).cursor;
  const r1 = await sync({ cursor: 0, device: a, changes: [{ kind: 'match', key: id, updated_at: '2026-12-18T10:00:00.000Z', data: { team_number: 26333, v: 1 } }] });
  assert.equal(r1.status, 200);
  assert.ok(!r1.json.changes.some((c) => c.key === id), 'own rows are not echoed');

  let got = (await pullAll(b, start)).changes.filter((c) => c.key === id);
  assert.equal(got.length, 1);
  assert.equal(got[0].data.v, 1);

  // An older write loses; a newer one wins.
  await sync({ device: b, changes: [{ kind: 'match', key: id, updated_at: '2026-12-18T09:00:00.000Z', data: { v: 0 } }] });
  await sync({ device: b, changes: [{ kind: 'match', key: id, updated_at: '2026-12-18T11:00:00.000Z', data: { v: 2 } }] });
  got = (await pullAll(a, 0)).changes.filter((c) => c.key === id);
  assert.equal(got.length, 1);
  assert.equal(got[0].data.v, 2);
});

test('board operations are stored once and come back in write order', async () => {
  const board = 'Q' + randomUUID().slice(0, 6);
  const ops = [1, 2, 3].map((n) => ({ kind: 'board_op', key: `${board}-op${n}`, updated_at: `2026-12-18T10:00:0${n}.000Z`, data: { board, n } }));
  await sync({ device: 'pen-1', changes: ops });
  await sync({ device: 'pen-1', changes: [{ ...ops[1], data: { board, n: 99 } }] }); // same op id again: ignored
  const got = (await pullAll('viewer')).changes.filter((c) => c.kind === 'board_op' && c.data.board === board);
  assert.deepEqual(got.map((c) => c.data.n), [1, 2, 3]);
});

test('bad items are rejected one by one; a bad request is 400', async () => {
  const r = await sync({ device: 'x', changes: [{ kind: 'pit', key: 'k-' + randomUUID(), updated_at: 't', data: [1] }] });
  assert.equal(r.status, 200);
  assert.equal(r.json.rejected.length, 1);
  assert.equal((await sync({ device: '', changes: [] })).status, 400);
  const too = Array.from({ length: 41 }, (_, i) => ({ kind: 'match', key: `k${i}`, updated_at: 't', data: {} }));
  assert.equal((await sync({ device: 'x', changes: too })).status, 400);
});

test('CORS: our Pages origin is allowed, others get no allow header', async () => {
  const ok = await sync({ device: 'c', changes: [] }, { origin: 'https://highaltitude9280.github.io' });
  assert.equal(ok.headers.get('access-control-allow-origin'), 'https://highaltitude9280.github.io');
  const pre = await fetch(`${URL_}/sync`, { method: 'OPTIONS', headers: { origin: 'https://highaltitude9280.github.io', 'access-control-request-method': 'POST' } });
  assert.equal(pre.status, 204);
  assert.match(pre.headers.get('access-control-allow-headers'), /x-team-key/);
  const bad = await sync({ device: 'c', changes: [] }, { origin: 'https://evil.example' });
  assert.equal(bad.headers.get('access-control-allow-origin'), null);
});

test('server errors still carry CORS headers', async () => {
  // A 404 goes through the same wrapper as a 500.
  const r = await fetch(`${URL_}/nope`, { headers: { origin: 'http://localhost:4173' } });
  assert.equal(r.status, 404);
  assert.equal(r.headers.get('access-control-allow-origin'), 'http://localhost:4173');
});
