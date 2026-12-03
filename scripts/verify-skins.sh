#!/usr/bin/env bash
# Checks a change to the skin layer in one command (docs/skin-development.md, "Checking a change"): builds the
# binaries and the styles, runs the skin checker on every built-in skin and the skin lint on their stylesheets, the
# Rust suite on SQLite (and on MySQL when one is given or started), the browser checks once per look (the default and
# each built-in skin) and the other browser specs. Every step's output goes to .local/verify/<time>/<step>.log and a
# summary is printed at the end; a failed step does not stop the others. Run it from anywhere in the repository.
#
#   scripts/verify-skins.sh                 everything on SQLite, MySQL too when GONOF_TEST_MYSQL_URL is set
#   scripts/verify-skins.sh --quick         the builds, the checker, the lint, the skin and layout tests, the skin
#                                           browser specs
#   scripts/verify-skins.sh --mysql         also start a throwaway MySQL (mysqld from MYSQLD or Homebrew's mysql@8.4)
#   scripts/verify-skins.sh --skins "ledger atrium"   the browser checks for these looks only ("default" is one)
#   scripts/verify-skins.sh --no-browser    without the browser checks and specs
#
# Redis: GONOF_TEST_REDIS_URL when set, else a throwaway redis-server on a free port, stopped at the end.
set -uo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root" || exit 1

quick=false
mysql=false
browser=true
looks="default atrium harbor ledger"
while [ $# -gt 0 ]; do
  case "$1" in
    --quick) quick=true ;;
    --mysql) mysql=true ;;
    --no-browser) browser=false ;;
    --skins) shift; looks="${1:-}" ;;
    -h|--help) sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
  shift
done

stamp=$(date +%Y%m%d-%H%M%S)
out="$root/.local/verify/$stamp"
mkdir -p "$out"
# Short paths: a MySQL socket path may not be longer than about 100 characters.
scratch=$(mktemp -d /tmp/gonof-verify.XXXXXX)
summary=()
failed=0
started_redis=""
started_mysql=""

cleanup() {
  if [ -n "$started_redis" ]; then redis-cli -p "$started_redis" shutdown nosave >/dev/null 2>&1; fi
  if [ -n "$started_mysql" ]; then mysqladmin -uroot -h127.0.0.1 -P"$started_mysql" shutdown >/dev/null 2>&1; fi
  rm -rf "$scratch"
}
trap cleanup EXIT

# step <name> <command...>: runs it with its output in <name>.log and records the result.
step() {
  local name=$1
  shift
  local log="$out/$name.log"
  local began=$SECONDS
  printf '%-40s' "$name"
  if "$@" >"$log" 2>&1; then
    local result=passed
  else
    local result=FAILED
    failed=$((failed + 1))
  fi
  local took=$((SECONDS - began))
  printf '%s (%ss)\n' "$result" "$took"
  summary+=("$(printf '%-40s %s (%ss)  %s' "$name" "$result" "$took" "$log")")
}

free_port() {
  local port=$1
  while lsof -iTCP:"$port" -sTCP:LISTEN >/dev/null 2>&1; do port=$((port + 1)); done
  echo "$port"
}

# Redis for the Rust suite.
if [ -z "${GONOF_TEST_REDIS_URL:-}" ]; then
  if ! command -v redis-server >/dev/null; then
    echo "GONOF_TEST_REDIS_URL is not set and redis-server is not installed" >&2
    exit 1
  fi
  port=$(free_port 6399)
  redis-server --port "$port" --save "" --appendonly no --daemonize yes --bind 127.0.0.1 --dir "$scratch" \
    >/dev/null || exit 1
  started_redis=$port
  export GONOF_TEST_REDIS_URL="redis://127.0.0.1:$port/0"
fi

# MySQL when asked for: a throwaway server in the scratch directory.
if $mysql && [ -z "${GONOF_TEST_MYSQL_URL:-}" ]; then
  mysqld=${MYSQLD:-}
  if [ -z "$mysqld" ]; then
    for candidate in /opt/homebrew/opt/mysql@8.4/bin/mysqld /usr/local/opt/mysql@8.4/bin/mysqld \
      "$(command -v mysqld)"; do
      if [ -x "$candidate" ]; then mysqld=$candidate; break; fi
    done
  fi
  if [ -z "$mysqld" ]; then
    echo "--mysql: no mysqld found; set MYSQLD" >&2
    exit 1
  fi
  base=$(cd "$(dirname "$mysqld")/.." && pwd)
  port=$(free_port 3399)
  "$mysqld" --initialize-insecure --datadir="$scratch/mysql" --basedir="$base" >"$out/mysql-init.log" 2>&1 || {
    echo "--mysql: initializing failed, see $out/mysql-init.log" >&2
    exit 1
  }
  "$mysqld" --datadir="$scratch/mysql" --basedir="$base" --port="$port" --bind-address=127.0.0.1 --mysqlx=OFF \
    --socket="$scratch/my.sock" >"$out/mysql.log" 2>&1 &
  for _ in $(seq 1 60); do
    if mysqladmin -uroot -h127.0.0.1 -P"$port" ping >/dev/null 2>&1; then started_mysql=$port; break; fi
    sleep 1
  done
  if [ -z "$started_mysql" ]; then
    echo "--mysql: the server did not start, see $out/mysql.log" >&2
    exit 1
  fi
  export GONOF_TEST_MYSQL_URL="mysql://root@127.0.0.1:$port/mysql"
fi

echo "Logs: $out"

# Builds: both binaries (the CLI shares the list of behavior modules) and the styles.
step build-binaries cargo build -p gono-forum-web --bins
step build-styles npm run build

# The checker, as a built-in skin, for every built-in skin.
for dir in apps/web/skins/*/; do
  id=$(basename "$dir")
  step "skin-check-$id" ./target/debug/gono-forum-cli skin check "$dir" --builtin
done

# What the built-in skins' stylesheets repeat or no longer need: resets of what nothing draws, copies of the core's
# declarations, a property set twice, a hand-written .sr-only that lacks a declaration (scripts/skin-lint.mjs).
step skin-lint node scripts/skin-lint.mjs --strict

# The Rust suite: the skin and layout tests only with --quick, else all of it.
skin_tests=(--lib --test skin_docs --test skins_http --test skin_frame_http --test skin_hooks_http
  --test skin_atrium_http --test skin_harbor_http --test skin_ledger_http --test default_layout_http
  --test layout_blocks_http --test layout_admin_http)
if $quick; then
  step rust-skins-sqlite env GONOF_TEST_BACKEND=sqlite \
    cargo test -p gono-forum-web "${skin_tests[@]}" --no-fail-fast -- --test-threads=4
else
  step rust-sqlite env GONOF_TEST_BACKEND=sqlite \
    cargo test -p gono-forum-web --no-fail-fast -- --test-threads=4
  if [ -n "${GONOF_TEST_MYSQL_URL:-}" ]; then
    step rust-mysql env -u GONOF_TEST_BACKEND \
      cargo test -p gono-forum-web --no-fail-fast -- --test-threads=4
  fi
fi

# The browser checks once per look, then the other specs.
if $browser; then
  for look in $looks; do
    if [ "$look" = default ]; then
      step "browser-checks-default" npx playwright test tests/e2e/checks.spec.js
    else
      step "browser-checks-$look" env GONOF_E2E_SKIN="$look" npx playwright test tests/e2e/checks.spec.js
    fi
  done
  if $quick; then
    step browser-skins npx playwright test tests/e2e/skins.spec.js
  else
    specs=()
    for spec in tests/e2e/*.spec.js; do
      case "$spec" in
        */checks.spec.js|*/screens.spec.js) ;;
        *) specs+=("$spec") ;;
      esac
    done
    step browser-specs npx playwright test "${specs[@]}"
  fi
fi

echo
echo "Summary ($out/summary.txt):"
printf '%s\n' "${summary[@]}" | tee "$out/summary.txt"
if [ "$failed" -gt 0 ]; then
  echo "$failed step(s) failed." | tee -a "$out/summary.txt"
  exit 1
fi
echo "Every step passed." | tee -a "$out/summary.txt"
