#!/usr/bin/env bash
set -euo pipefail

if (( EUID == 0 )); then
  echo "Run as your normal user, without sudo." >&2
  exit 1
fi
mode=setup
keep_wifi=0
workspace="$HOME/checkin6_five"
while (( $# )); do
  case "$1" in
    --check) mode=check ;;
    --keep-wifi) keep_wifi=1 ;;
    --prepare-db) mode=prepare ;;
    --prepare) mode=crates ;;
    --workspace) shift; workspace="${1:?Missing workspace path}" ;;
    *) echo "Usage: bash p6_five_team_setup.sh [--check | --prepare | --prepare-db] [--keep-wifi] [--workspace /absolute/path/checkin6_five]" >&2; exit 1 ;;
  esac
  shift
done
[[ "$workspace" == /*/checkin6_five ]] || { echo "Workspace must be an absolute path ending in /checkin6_five." >&2; exit 1; }
script_path="$(cd -- "$(dirname -- "$0")" && pwd)/$(basename -- "$0")"
image=postgres:16-alpine
backend=none
runtime=''
pg_bin=''

# Prefer installed server tools; otherwise use a working container runtime.
if command -v initdb >/dev/null 2>&1 && command -v pg_ctl >/dev/null 2>&1 \
   && command -v psql >/dev/null 2>&1; then
  pg_bin="$(dirname -- "$(command -v initdb)")"
  backend=native
else
  for candidate in /usr/lib/postgresql/*/bin; do
    if [[ -x "$candidate/initdb" && -x "$candidate/pg_ctl" && -x "$candidate/psql" ]]; then
      pg_bin="$candidate"
      backend=native
      break
    fi
  done
fi
if [[ "$backend" == none && "$mode" != crates ]]; then
  for candidate in docker podman; do
    if command -v "$candidate" >/dev/null 2>&1 && "$candidate" info >/dev/null 2>&1; then
      runtime="$(command -v "$candidate")"
      backend=container
      break
    fi
  done
fi
if [[ "$mode" != crates ]]; then
  if [[ "$backend" == none ]]; then
    echo "No usable local PostgreSQL server tools or Docker/Podman runtime found." >&2
    echo "Ask the assessor to prepare installed PostgreSQL server tools or a working Docker/Podman runtime." >&2
    exit 1
  fi
  if [[ "$backend" == container ]]; then
    if ! "$runtime" image inspect "$image" >/dev/null 2>&1; then
      if [[ "$mode" == prepare ]]; then
        echo "Downloading the requested PostgreSQL image. Size depends on cached layers and platform."
        "$runtime" pull "$image"
      else
        echo "Database image is not cached. No download was started." >&2
        echo "Prepare beforehand with: bash p6_five_team_setup.sh --prepare-db" >&2
        exit 1
      fi
    fi
  fi
fi
if [[ "$mode" == prepare ]]; then
  echo "Database prerequisites ready ($backend). No workspace was created."
  exit 0
fi

missing=()
for tool in rustc cargo cc curl jq base64 tar gzip awk tail sha256sum mktemp mv date chmod; do
  command -v "$tool" >/dev/null 2>&1 || missing+=("$tool")
done
if (( ${#missing[@]} )); then
  printf 'Missing required tools: %s\n' "${missing[*]}" >&2
  echo "No downloads were started. Install or enter an environment with only the missing tools, then retry." >&2
  exit 1
fi
if [[ "$mode" == setup && -x "$workspace/bin/db-admin" && -f "$workspace/.environment" ]]    && "$workspace/bin/db-admin" -d postgres -Atqc 'SELECT 1' >/dev/null 2>&1; then
  echo "A previous assessment database is still running. Stop it with $workspace/bin/stop-db before rerunning setup." >&2
  exit 1
fi
[[ "$mode" != setup || -d "$(dirname -- "$workspace")" ]] || { echo "Workspace parent does not exist." >&2; exit 1; }
stage="$(mktemp -d "${TMPDIR:-/tmp}/p6-five-setup.XXXXXX")"
cleanup_stage() { rm -rf -- "$stage"; }
trap cleanup_stage EXIT
printf 'fn main() {}\n' | rustc --edition=2021 - -o "$stage/compiler-check"
"$stage/compiler-check"
payload_line="$(awk '/^__P6_FIVE_PAYLOAD_BELOW__$/ { print NR + 1; exit }' "$script_path")"
tail -n +"$payload_line" "$script_path" | base64 --decode > "$stage/payload.tar.gz"
printf '%s  %s\n' 'bb8aeccaf7e47fb317b53c2fa23f6ce8f65e5e751ac8fd027c2f8a09ae714cc5' "$stage/payload.tar.gz" | sha256sum --check --status
mkdir -p "$stage/workspace"
tar --no-same-owner -xzf "$stage/payload.tar.gz" -C "$stage/workspace"
mkdir -p "$stage/workspace/bin"
cache_root="${XDG_CACHE_HOME:-$HOME/.cache}/ti-p6-five"
mkdir -p "$cache_root/target"
export CARGO_TARGET_DIR="$cache_root/target"
export CARGO_PROFILE_DEV_DEBUG=0
if [[ "$mode" == crates ]]; then
  echo "Preparing the requested Rust crates and binaries. This may download missing dependencies."
  export CARGO_NET_OFFLINE=false
  cargo clean --locked --manifest-path "$stage/workspace/api/Cargo.toml" --package academy-api
  cargo build --locked --manifest-path "$stage/workspace/api/Cargo.toml" --bins --all-features --jobs "${P6_BUILD_JOBS:-2}"
  echo "Rust dependencies prepared. No assessment workspace was created."
  exit 0
fi
# Keep cached dependencies while rebuilding this extracted application.
if ! cargo clean --offline --locked --manifest-path "$stage/workspace/api/Cargo.toml" --package academy-api \
   || ! cargo build --offline --locked --manifest-path "$stage/workspace/api/Cargo.toml" --bins --all-features --jobs "${P6_BUILD_JOBS:-2}"; then
  echo "Offline build did not complete. No automatic download was started." >&2
  echo "Before assessment, explicitly prepare with: bash p6_five_team_setup.sh --prepare" >&2
  exit 1
fi
if [[ "$mode" == check ]]; then
  echo "Tool and offline build checks passed. No assessment workspace was created or reset."
  echo "Database prerequisites ready ($backend); startup is checked during setup."
  exit 0
fi
if [[ -e "$workspace" || -L "$workspace" ]]; then
  backup="${workspace}.backup.$(date +%Y%m%d-%H%M%S).$$"
  mv -- "$workspace" "$backup"
  printf 'Previous workspace saved at %s\n' "$backup"
fi
mv -- "$stage/workspace" "$workspace"

chmod +x "$workspace/bin/"*
setup_complete=0
on_setup_exit() {
  local status=$?
  cleanup_stage
  if (( ! setup_complete )); then
    echo "Setup could not finish. See $workspace/database-startup.log." >&2
    if [[ -f "$workspace/database-startup.log" ]]; then tail -n 12 "$workspace/database-startup.log" >&2; fi
    if [[ -f "$workspace/database-server.log" ]]; then tail -n 12 "$workspace/database-server.log" >&2; fi
    if [[ -x "$workspace/bin/stop-db" ]]; then "$workspace/bin/stop-db" >/dev/null 2>&1 || true; fi
    if [[ -n "${pg_socket:-}" ]]; then rmdir -- "$pg_socket" 2>/dev/null || true; fi
  fi
  return "$status"
}
trap on_setup_exit EXIT
pg_socket=''
container_name=''
database_prefix=''
database_suffix='?sslmode=disable'
if [[ "$backend" == native ]]; then
  pg_socket="$(mktemp -d /tmp/p6-five-pg.XXXXXX)"
  data_dir="$workspace/.database"
  "$pg_bin/initdb" -D "$data_dir" -U checkin -A trust --no-locale -E UTF8 > "$workspace/database-startup.log" 2>&1
  printf "\nlisten_addresses = ''\nunix_socket_directories = '%s'\n" "$pg_socket" >> "$data_dir/postgresql.conf"
  printf '#!/usr/bin/env bash\nset -e\n%q -D %q -m fast -w stop\nrmdir -- %q\n' "$pg_bin/pg_ctl" "$data_dir" "$pg_socket" > "$workspace/bin/stop-db"
  chmod +x "$workspace/bin/stop-db"
  "$pg_bin/pg_ctl" -D "$data_dir" -l "$workspace/database-server.log" -w start >> "$workspace/database-startup.log" 2>&1
  database_prefix='postgresql://checkin@localhost/'
  database_suffix="?host=${pg_socket}&sslmode=disable"
else
  container_name="checkin6_five-${UID}-$(date +%Y%m%d%H%M%S)-$$"
  printf '#!/usr/bin/env bash\nexec %q rm -f %q\n' "$runtime" "$container_name" > "$workspace/bin/stop-db"
  chmod +x "$workspace/bin/stop-db"
  "$runtime" run --pull=never -d --name "$container_name" \
    --label academy.assessment=p6 --label "academy.owner=$UID" \
    -e POSTGRES_PASSWORD=assessment-local -p 127.0.0.1::5432 "$image" > "$workspace/database-startup.log" 2>&1
  db_port="$("$runtime" port "$container_name" 5432/tcp | head -1 | awk -F: '{print $NF}')"
  database_prefix="postgresql://postgres:assessment-local@127.0.0.1:${db_port}/"
fi
printf 'export BACKEND=%q\nexport PG_BIN=%q\nexport PG_SOCKET=%q\nexport CONTAINER_RUNTIME=%q\nexport CONTAINER_NAME=%q\nexport DATABASE_PREFIX=%q\nexport DATABASE_SUFFIX=%q\nexport CARGO_TARGET_DIR=%q\nexport CARGO_NET_OFFLINE=true\nexport CARGO_PROFILE_DEV_DEBUG=0\n' \
  "$backend" "$pg_bin" "$pg_socket" "$runtime" "$container_name" "$database_prefix" "$database_suffix" "$CARGO_TARGET_DIR" > "$workspace/.environment"
chmod 600 "$workspace/.environment"
ready=0
for (( attempt=0; attempt<60; attempt++ )); do
  if [[ "$backend" == container ]] && ! "$runtime" exec "$container_name" sh -c 'test "$(cat /proc/1/comm)" = postgres' >/dev/null 2>&1; then
    sleep 1; continue
  fi
  if "$workspace/bin/db-admin" -d postgres -Atqc 'SELECT 1' >/dev/null 2>&1; then ready=1; break; fi
  sleep 1
done
if (( ! ready )); then
  echo "Database startup failed. Inspect $workspace/database-startup.log and use bin/stop-db before retrying." >&2
  exit 1
fi
for id in 02 03 04 05; do
  "$workspace/bin/db-admin" -d postgres -v ON_ERROR_STOP=1 -c "CREATE DATABASE p6f_q$id" >> "$workspace/database-startup.log" 2>&1
  "$workspace/bin/db-admin" -d "p6f_q$id" -v ON_ERROR_STOP=1 < "$workspace/sql/schema.sql" >> "$workspace/database-startup.log" 2>&1
done
setup_complete=1
echo "Database ready. Four separate question databases were prepared."
cleanup_stage
trap - EXIT
printf 'Ready: %s\n' "$workspace"
echo 'Start a question with bin/start-question NUMBER. Run question 2 with bin/run-job JOB_ID.'
disable_assessment_wifi() {
  if ! command -v nmcli >/dev/null 2>&1; then
    echo 'Wi-Fi was not disabled: NetworkManager nmcli is unavailable.' >&2
    return 1
  fi
  local wifi_state
  if nmcli radio wifi off; then
    wifi_state="$(LC_ALL=C nmcli radio wifi 2>/dev/null)" || wifi_state=unknown
    if [[ "$wifi_state" == disabled ]]; then
      echo 'Wi-Fi disabled. Local assessment services remain available.'
      echo 'After the assessment, restore it with: nmcli radio wifi on'
      return 0
    fi
  fi
  echo 'Wi-Fi could not be confirmed disabled. NetworkManager may require permission.' >&2
  return 1
}
if (( ! keep_wifi )) && ! disable_assessment_wifi; then
  echo 'Turn Wi-Fi off manually before starting the questions. Setup is complete.' >&2
fi
if [[ -t 0 ]]; then
  cd -- "$workspace"
  source "$workspace/.environment"
  export PATH="$workspace/bin:$PATH"
  echo "Keep this Bash terminal open for the assessment."
  exec bash --noprofile --norc -i
fi
exit 0
__P6_FIVE_PAYLOAD_BELOW__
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
6KvvTtG///ngyemDJ08eP9lo6qyo6snBYiX3qEZA4wFY3GGXFMt7zlwH7+6sguL5+sE0+92PuBol
TzukOT05bFp/914vjc5wodkoN+tncricV3fvXi4mXOWbUfp8vyhobZ01rH7WzB3O4bk0x/OoOAJN
f/1rb3bLt7N+nTX55GQh+N27vXerl/p7Rldk/yfjdH/Qj3uw/Dez/+Lys2X8r7iN//149n9m2z/M
ll/jzN20zm8X8a0LQ/24MWaTe73ZS7LL5xexR2UiVjjvM2J8i+dLP/SX8y8vvABzNym9tSoGvf70
M1qg/UTfhX69Q6WYe6tCNSFD8yvMNQwFNq3pyEkZ1F0mcmam8eEx262Ke82HvFXtNsq2adK349HZ
72dd9YB+++XudjWbvM3FT3or324a9xT3WmlYq91pNw8rBogudhMDdNXVLkWkkVhq80tdSa2eDf8K
5rgYD9bCll6Rn/2br5599Yevnj44/eHJdweXwUurb5MbfBGYupBkbaotjMVZ+OU0jYZDXKHZ69ZE
1JuXh5/i5nPNvbzHUsDL31xKuCnbzDiF8/OT+dJYjYMjt0d73FdjTZojy+PDRnqykXiCYbt7PAXq
WosIw+VCzphOk+3O+ur7h6dfffPNkwdPn6701cq7u7qKrkhegzJs3EhzGz0swPzP0vl3809OThoA
Nr/1ZlfRZxtzaaZjZt2yuPy9Hjpo87fNV8Yrv751S+zzQfF+Oe73HmTUrdZt9r857LNm/5llkt/a
/4/x+N1v719MxvdpGkBx9KDgXtyZQAUclYtR77x/Xmgh3hmPRtMvDj45TLl3dNTDk9wfN2cEmlfs
4O794+OD3qef9s5f57sHd37Gd9/yk3/94TKmNMfef4DoPXv4+FHvx3NyMM8CViY/vTu4k0itHnzy
8wGF6oq/yr+qv+q7vc8/7/0/d3slvRj1PvtmoXyXvqqTnujJnurpz3pffio+75Vf+tMex2/KJKQ7
kxf9Or3TRJ7W3tErELfeZ/+LifxZc5s7tEeJZyTW/VnrjkI+6w8Peke5d3Bu6unPn4Dw4Sv/dnDn
n2D9z6T/m61/uRn/ybi4Xf9/v+t/frx3vsCOceH+eDQ8a6pL9mvvxx/x0R+++vrfHzz65oB2p4bA
i69K76efPu9NX5ThHQonbRbo9388/cPDR/dJX2Bp/lfv6MXszaeP8eNneOuHXnMSGGqjWaq1v1ja
Xz9+9Oyrh48AUJ/88OjZwz89OJhd86i/9uGjr+iTRh/R5X/oLejJP8HSX65/iFumRwvN+vHXv7Sb
/J+TSrhd//9A9n99ji2xAIz/mhk+mMEAWOzHj2bU8vTps8fff8F7v1+oE6zV2dWOSSvcafDBwX8s
LvzJzw2v7M2+0Xs600QVZGLSe11AocdlGvrDko8PbnnFYv3Pzvv87fC/2Dr/z7i6Xf//kPZ/dm5s
h4JYO3T2bo7RE6Wm6OEz3Onniz417GhU6wArGM+oEGGhJp2FYb9CAxw1Z5Xn911PbQGlQiWOenSA
/OjywPLsJX4ya9c/nVKgrm/ODf7t7D8Xdmv/X+nb/f9/KPu/PsdW7f/15P/pzCV4U+p/hfK5wiFA
h1t7q35kkmH5+vsnD759+F/vZp4BOkay8tnTH76lz5YXWXGw0jVWXp4cYa5TtetjfuLkJ3Qa5U5D
hlY9tb0v/m/v/8P3fjz+ic3/4yc/siP/0798AorU++tfe29nHXPwA23e9Aaj0XkM6eXqjTEaq13T
e3dnpknjRX+Qf7UOPZh5R1bU6PIdqFHiTm+/N6d/+OHhd9+cQp9DbvFuB1I7mYWP3L+/Lj8avmRx
Xz354+PTZ/j3wbPTbx4+uZ9LvHh+v7nZLXzrSv9PadSXW+YfH/9psZX/QeGtW/3/j4j/VpQkac+F
hqTnJ0dzfbCqJZl+937qmendunmJJmm6/yoV2FzgMmpnDU3qvzPH0Rqb3iP/u+r8n9R2K/6D3+Z/
+SiPPzz448NHn9/55snj73tYM989WAnXu7cM7P/8ziwobv6VZbz/LOIPWOoPD3GZZ70/Pnj04AkF
z9EZgG8efPvVD9896331tPfwmwePnj189t+97588/NNXT/679+8P/vve5Sn63rMH//Ws9+gx/vvh
u+/uLROjvFz/YHnFzyjn3GcrZ+4p0PDBHx88ufzq1//7wdf/3pufS/vyix67e+fuhhSXgnYgx2Vs
4uIay6ZANz148uDR1w+eXp6r7+d51GATvbhL/q8fP3r67MlXdKXLhp4ubtP87PRi2Aco7v3w6CHw
dG81unJ23UbmXef6l4fUZ+cUemsH/GdRp5991cQyJOjIfvrs3qLPe3ze8EOC5bn0BiHu/PS70fPn
FBG7yFNDXxqdT/BHLb8Dxd87p3jifiorF5EbrV4dqG0Z563uHXJcYVDCeFjG/1Z+CWfng3JMqvoz
GvjHf/rTw2ef32LGXfp/Fq+5PwNwnf4XW/m/mJa3/r+P8rjV67d6/e9Yr98q8NvH7eP2cfu4fdw+
bh+3j9vH7eP2cfu4fdw+bh+3j9vH7eP2cfu4fdw+bh+3j9vH7eP2cfu4fdw+bh//9I//H4kHxaMA
aAEA
