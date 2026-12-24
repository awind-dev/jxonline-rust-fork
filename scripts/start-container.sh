#!/usr/bin/env bash
set -euo pipefail

# Same service arguments/environment as start.sh, using prebuilt binaries.
export JX_BIND_HOST="${JX_BIND_HOST:-0.0.0.0}"
export JX_GS_LISTEN_HOST="${JX_GS_LISTEN_HOST:-0.0.0.0}"
export JX_GS_LINK_HOST="${JX_GS_LINK_HOST:-127.0.0.1}"
export JX_PUBLIC_HOST="${JX_PUBLIC_HOST:-127.0.0.1}"
JX_GODDESS_DIR="${JX_GODDESS_DIR:-/app/data/roledb}"
JX_SERVER_DATA="${JX_SERVER_DATA:-/app/data/server}"
JX_GODDESS_PORT="${JX_GODDESS_PORT:-5001}"
JX_BISHOP_CLIENT_PORT="${JX_BISHOP_CLIENT_PORT:-5622}"
JX_BISHOP_GS_PORT="${JX_BISHOP_GS_PORT:-5632}"
JX_GS_PORT="${JX_GS_PORT:-6666}"

if [[ ! -d "$JX_SERVER_DATA/settings" || ! -d "$JX_SERVER_DATA/maps" ]]; then
    echo "LỖI: cần mount dữ liệu server đã chuẩn bị vào $JX_SERVER_DATA (settings/, maps/)." >&2
    exit 1
fi
require_config() (
    # Match DataRoot's case-insensitive lookup, without changing shell options.
    shopt -s nocasematch
    local candidate selected="" count=0
    for candidate in "$1"/*; do
        if [[ "${candidate##*/}" == "$2" ]]; then
            selected="$candidate"
            count=$((count + 1))
        fi
    done
    if [[ "$count" != 1 || ! -f "$selected" || ! -s "$selected" ]]; then
        echo "LỖI: cần đúng một file cấu hình không rỗng: $1/$2" >&2
        exit 1
    fi
)
require_config "$JX_SERVER_DATA/maps" worldset.ini
require_config "$JX_SERVER_DATA/settings" maplist.ini
mkdir -p "$JX_GODDESS_DIR" .run
if [[ -z "${JX_INTERNAL_TOKEN:-}" ]]; then
    JX_INTERNAL_TOKEN="$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')"
fi
export JX_INTERNAL_TOKEN

pids=()
cleanup() {
    local i
    # Stop dependants before RoleDB, and reap all children.
    for ((i=${#pids[@]}-1; i>=0; i--)); do
        kill "${pids[i]}" 2>/dev/null || true
    done
    for pid in "${pids[@]}"; do
        wait "$pid" 2>/dev/null || true
    done
}
trap cleanup EXIT
trap 'exit 143' TERM
trap 'exit 130' INT

wait_for_port() {
    local name="$1" pid="$2" port="$3" timeout_s="$4"
    local logfile="${5:-}" last_size=-1 size
    local deadline=$((SECONDS + timeout_s))
    while ((SECONDS < deadline)); do
        if ! kill -0 "$pid" 2>/dev/null; then
            echo "LỖI: $name đã thoát trước khi mở cổng $port." >&2
            return 1
        fi
        if (exec 3<>"/dev/tcp/127.0.0.1/$port" && exec 3>&-) 2>/dev/null; then
            return 0
        fi
        if [[ -n "$logfile" && -f "$logfile" ]]; then
            size="$(wc -c < "$logfile")"
            if [[ "$size" != "$last_size" ]]; then
                last_size="$size"
                deadline=$((SECONDS + timeout_s))
            fi
        fi
        sleep 0.2
    done
    echo "LỖI: quá thời gian chờ $name mở cổng $port (${timeout_s}s)." >&2
    return 1
}

goddess "$JX_GODDESS_DIR" "$JX_GODDESS_PORT" &
pids+=("$!")
wait_for_port goddess "${pids[0]}" "$JX_GODDESS_PORT" 30

bishop "$JX_BISHOP_CLIENT_PORT" "$JX_BISHOP_GS_PORT" "127.0.0.1:$JX_GODDESS_PORT" &
pids+=("$!")
wait_for_port bishop "${pids[1]}" "$JX_BISHOP_GS_PORT" 30
wait_for_port bishop "${pids[1]}" "$JX_BISHOP_CLIENT_PORT" 30

: > .run/gameserver.log
gameserver "$JX_SERVER_DATA" "$JX_GS_PORT" "127.0.0.1:$JX_GODDESS_PORT" "127.0.0.1:$JX_BISHOP_GS_PORT" \
    > >(tee .run/gameserver.log) 2>&1 &
pids+=("$!")
wait_for_port gameserver "${pids[2]}" "$JX_GS_PORT" "${JX_GS_TIMEOUT:-180}" .run/gameserver.log
echo "Cụm server đã mở cổng Bishop $JX_BISHOP_CLIENT_PORT và GameServer $JX_GS_PORT."

# Any service exit stops the whole cluster, including an unexpected exit 0.
set +e
wait -n "${pids[@]}"
status=$?
set -e
echo "LỖI: một dịch vụ đã dừng; đang dừng cụm server." >&2
if [[ "$status" == 0 ]]; then status=1; fi
exit "$status"
