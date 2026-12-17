#!/bin/sh
# Starts the sync Worker locally (wrangler dev + local D1), runs the API tests
# and the two-browser sync e2e against it, then stops it.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root/crates/api"
export WRANGLER_SEND_METRICS=false WRANGLER_HIDE_BANNER=true
[ -f .dev.vars ] || printf 'TEAM_KEY=local-test-key\n' > .dev.vars
npx wrangler d1 migrations apply scouting-2027 --local >/dev/null
npx wrangler dev --port 8787 >/dev/null 2>&1 &
pid=$!
trap 'kill $pid 2>/dev/null || true' EXIT
i=0
until curl -s localhost:8787/health >/dev/null 2>&1; do
  i=$((i + 1)); [ $i -gt 90 ] && { echo "wrangler dev did not start"; exit 1; }
  sleep 1
done
node --test test/*.test.mjs
cd "$root"
SYNC_API=http://localhost:8787 SYNC_KEY=local-test-key npx playwright test --config playwright.v2.config.ts --trace off e2e/sync.spec.ts
