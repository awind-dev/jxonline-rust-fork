#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT"

JX_GODDESS_DIR="${JX_GODDESS_DIR:-data/roledb}"
JX_GODDESS_PORT="${JX_GODDESS_PORT:-5001}"
JX_BISHOP_CLIENT_PORT="${JX_BISHOP_CLIENT_PORT:-5622}"
JX_BISHOP_GS_PORT="${JX_BISHOP_GS_PORT:-5632}"
JX_SERVER_DATA="${JX_SERVER_DATA:-data/server}"
JX_GS_PORT="${JX_GS_PORT:-6666}"
JX_GS_TIMEOUT="${JX_GS_TIMEOUT:-60}"
JX_PUBLIC_HOST="${JX_PUBLIC_HOST:-127.0.0.1}"
JX_CLIENT_DATA="${JX_CLIENT_DATA:-data/client}"
JX_LOG_DIR="${JX_LOG_DIR:-logs}"
JX_RUN_DIR="${JX_RUN_DIR:-.run}"
JX_RELEASE="${JX_RELEASE:-0}"
JX_BIND_HOST="${JX_BIND_HOST:-127.0.0.1}"
JX_GS_LINK_HOST="${JX_GS_LINK_HOST:-127.0.0.1}"
JX_GS_LISTEN_HOST="${JX_GS_LISTEN_HOST:-127.0.0.1}"
if [[ -z "${JX_INTERNAL_TOKEN:-}" ]]; then
    JX_INTERNAL_TOKEN="$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')"
fi
export JX_INTERNAL_TOKEN JX_BIND_HOST JX_GS_LINK_HOST JX_GS_LISTEN_HOST
if [[ -z "${JX_PAK_ROOT:-}" ]]; then
    for cand in "$ROOT/VLOFFLINE/Client" "$HOME/Downloads/VLOFFLINE/Client" "$ROOT/VoLam_Client" "$HOME/Downloads/VoLam_Client"; do
        if [[ -f "$cand/package.ini" || -f "$cand/Package.ini" ]]; then
            export JX_PAK_ROOT="$cand"
            break
        fi
    done
fi

usage() {
    cat <<'EOF'
JX Online Rust — Service Launcher

Cách dùng:
  ./start.sh              Build & chạy Goddess + Bishop + GameServer (foreground, Ctrl+C để dừng)
  ./start.sh -c|--client  Build & chạy tất cả server + mở luôn Game Client
  ./start.sh -d|--daemon  Chạy nền tất cả server (lưu PID vào .run/, log vào logs/)
  ./start.sh status       Kiểm tra trạng thái các tiến trình đang chạy nền
  ./start.sh stop         Dừng sạch tất cả tiến trình đang chạy nền
  ./start.sh -h|--help    Hiển thị hướng dẫn này

Biến môi trường tùy chọn:
  JX_RELEASE=1                 Build & chạy bản --release
  JX_GODDESS_DIR=data/roledb   Thư mục lưu tài khoản & nhân vật
  JX_GODDESS_PORT=5001         Cổng Goddess (RoleDB)
  JX_BISHOP_CLIENT_PORT=5622   Cổng Bishop cho Client đăng nhập
  JX_BISHOP_GS_PORT=5632       Cổng Bishop cho GameServer kết nối
  JX_GS_PORT=6666              Cổng GameServer cho Client vào game
  JX_GS_TIMEOUT=60             Số giây tối đa log GameServer được đứng yên khi chờ mở cổng
  JX_PUBLIC_HOST=127.0.0.1     IP công khai GameServer gửi cho Client qua Bishop
  JX_PAK_ROOT=/path/to/Client  (Tùy chọn) Gắn trực tiếp package.ini + .pak từ full Client VLTK 1
EOF
}

port_open() {
    local port="$1"
    (exec 3<>"/dev/tcp/127.0.0.1/$port" && exec 3>&-) 2>/dev/null
}

wait_for_port() {
    local name="$1"
    local pid="$2"
    local port="$3"
    local logfile="$4"
    local timeout_s="$5"
    # 6th arg = 1: timeout_s counts from the last log growth, not from start.
    local extend_on_log="${6:-0}"
    local deadline=$((SECONDS + timeout_s))
    local last_size=-1
    local size

    while (( SECONDS < deadline )); do
        if ! kill -0 "$pid" 2>/dev/null; then
            echo "LỖI: $name (pid $pid) đã thoát bất ngờ trước khi mở cổng $port." >&2
            if [[ -f "$logfile" ]]; then
                echo "--- 20 dòng cuối của $logfile ---" >&2
                tail -n 20 "$logfile" >&2 || true
            fi
            return 1
        fi
        if port_open "$port"; then
            return 0
        fi
        if [[ "$extend_on_log" == "1" && -f "$logfile" ]]; then
            size="$(wc -c <"$logfile" 2>/dev/null || echo 0)"
            size="${size//[[:space:]]/}"
            if [[ "$size" != "$last_size" ]]; then
                last_size="$size"
                deadline=$((SECONDS + timeout_s))
            fi
        fi
        sleep 0.2
    done

    if [[ "$extend_on_log" == "1" ]]; then
        echo "LỖI: $name chưa mở cổng $port và log không thay đổi trong ${timeout_s}s (đặt JX_GS_TIMEOUT để chờ lâu hơn)." >&2
    else
        echo "LỖI: Quá thời gian chờ $name mở cổng $port (${timeout_s}s)." >&2
    fi
    if [[ -f "$logfile" ]]; then
        tail -n 20 "$logfile" >&2 || true
    fi
    return 1
}

wait_for_log() {
    local name="$1"
    local pid="$2"
    local logfile="$3"
    local pattern="$4"
    local timeout_s="$5"
    local deadline=$((SECONDS + timeout_s))

    while (( SECONDS < deadline )); do
        if ! kill -0 "$pid" 2>/dev/null; then
            echo "LỖI: $name (pid $pid) đã thoát trong lúc chờ '$pattern'." >&2
            [[ -f "$logfile" ]] && tail -n 20 "$logfile" >&2 || true
            return 1
        fi
        if [[ -f "$logfile" ]] && grep -q "$pattern" "$logfile" 2>/dev/null; then
            return 0
        fi
        sleep 0.2
    done

    echo "LỖI: Quá thời gian chờ $name ghi log '$pattern' (${timeout_s}s)." >&2
    [[ -f "$logfile" ]] && tail -n 20 "$logfile" >&2 || true
    return 1
}

stop_pid() {
    local name="$1"
    local pid="$2"
    [[ -z "$pid" ]] && return 0
    if ! kill -0 "$pid" 2>/dev/null; then
        return 0
    fi
    echo "-> Đang dừng $name (pid $pid)..."
    kill "$pid" 2>/dev/null || true
    local i
    for ((i = 0; i < 50; i++)); do
        if ! kill -0 "$pid" 2>/dev/null; then
            return 0
        fi
        sleep 0.1
    done
    echo "-> Buộc dừng $name (pid $pid)..."
    kill -9 "$pid" 2>/dev/null || true
}

stop_from_pidfile() {
    local name="$1"
    local pidfile="$JX_RUN_DIR/$name.pid"
    if [[ -f "$pidfile" ]]; then
        local pid
        pid="$(cat "$pidfile" 2>/dev/null || true)"
        if [[ -n "$pid" ]]; then
            stop_pid "$name" "$pid"
        fi
        rm -f "$pidfile"
    fi
}

cmd_stop() {
    echo "Đang dừng các dịch vụ JX Online..."
    stop_from_pidfile gameserver
    stop_from_pidfile bishop
    stop_from_pidfile goddess
    echo "Đã dừng xong."
}

cmd_status() {
    local svc pidfile pid state port_list p port_str
    for svc in goddess bishop gameserver; do
        pidfile="$JX_RUN_DIR/$svc.pid"
        pid=""
        state="stopped"
        if [[ -f "$pidfile" ]]; then
            pid="$(cat "$pidfile" 2>/dev/null || true)"
            if [[ -n "$pid" ]] && kill -0 "$pid" 2>/dev/null; then
                state="running (pid $pid)"
            else
                state="stale pidfile ($pid)"
            fi
        fi
        case "$svc" in
            goddess) port_list="$JX_GODDESS_PORT" ;;
            bishop) port_list="$JX_BISHOP_CLIENT_PORT $JX_BISHOP_GS_PORT" ;;
            gameserver) port_list="$JX_GS_PORT" ;;
        esac
        port_str=""
        for p in $port_list; do
            if port_open "$p"; then
                port_str+=" $p:UP"
            else
                port_str+=" $p:DOWN"
            fi
        done
        printf "  %-10s : %-24s ports:%s\n" "$svc" "$state" "$port_str"
    done
}

MODE="foreground"
case "${1:-}" in
    "") MODE="foreground" ;;
    -c|--client) MODE="client" ;;
    -d|--daemon) MODE="daemon" ;;
    status)
        cmd_status
        exit 0
        ;;
    stop)
        cmd_stop
        exit 0
        ;;
    -h|--help)
        usage
        exit 0
        ;;
    *)
        echo "Tham số không hợp lệ: $1" >&2
        usage >&2
        exit 1
        ;;
esac

mkdir -p "$JX_LOG_DIR" "$JX_RUN_DIR" "$JX_GODDESS_DIR"

for svc in goddess bishop gameserver; do
    pidfile="$JX_RUN_DIR/$svc.pid"
    if [[ -f "$pidfile" ]]; then
        old_pid="$(cat "$pidfile" 2>/dev/null || true)"
        if [[ -n "$old_pid" ]] && kill -0 "$old_pid" 2>/dev/null; then
            echo "LỖI: $svc đang chạy (pid $old_pid). Hãy chạy './start.sh stop' trước." >&2
            exit 1
        fi
        rm -f "$pidfile"
    fi
done

for port in "$JX_GODDESS_PORT" "$JX_BISHOP_CLIENT_PORT" "$JX_BISHOP_GS_PORT" "$JX_GS_PORT"; do
    if port_open "$port"; then
        echo "LỖI: Cổng $port đang được sử dụng. Hãy chạy './start.sh stop' hoặc đổi port qua biến môi trường." >&2
        exit 1
    fi
done

CARGO_FLAGS=()
BIN_PROFILE="debug"
if [[ "$JX_RELEASE" == "1" ]]; then
    CARGO_FLAGS+=(--release)
    BIN_PROFILE="release"
fi
BIN_DIR="$ROOT/target/$BIN_PROFILE"

PKGS=(-p goddess -p bishop -p gameserver)
if [[ "$MODE" == "client" ]]; then
    PKGS+=(-p client)
fi

echo "==> Đang build (${BIN_PROFILE}): ${PKGS[*]} ..."
cargo build ${CARGO_FLAGS[@]+"${CARGO_FLAGS[@]}"} "${PKGS[@]}"

GODDESS_PID=""
BISHOP_PID=""
GS_PID=""
CLEANED=0
DAEMON_READY=0

cleanup() {
    if [[ "$CLEANED" -eq 1 ]]; then
        return
    fi
    if [[ "$MODE" == "daemon" && "$DAEMON_READY" -eq 1 ]]; then
        return
    fi
    CLEANED=1
    echo ""
    echo "==> Đang dừng cụm server..."
    stop_pid "gameserver" "$GS_PID"
    stop_pid "bishop" "$BISHOP_PID"
    stop_pid "goddess" "$GODDESS_PID"
    rm -f "$JX_RUN_DIR/gameserver.pid" "$JX_RUN_DIR/bishop.pid" "$JX_RUN_DIR/goddess.pid"
}

trap cleanup EXIT INT TERM

echo "==> [1/3] Khởi động Goddess (RoleDB) trên cổng $JX_GODDESS_PORT..."
nohup "$BIN_DIR/goddess" "$JX_GODDESS_DIR" "$JX_GODDESS_PORT" \
    >"$JX_LOG_DIR/goddess.log" 2>&1 </dev/null &
GODDESS_PID=$!
echo "$GODDESS_PID" > "$JX_RUN_DIR/goddess.pid"
wait_for_port "goddess" "$GODDESS_PID" "$JX_GODDESS_PORT" "$JX_LOG_DIR/goddess.log" 30

echo "==> [2/3] Khởi động Bishop (Gateway) trên cổng client:$JX_BISHOP_CLIENT_PORT / gs:$JX_BISHOP_GS_PORT..."
nohup "$BIN_DIR/bishop" "$JX_BISHOP_CLIENT_PORT" "$JX_BISHOP_GS_PORT" "127.0.0.1:$JX_GODDESS_PORT" \
    >"$JX_LOG_DIR/bishop.log" 2>&1 </dev/null &
BISHOP_PID=$!
echo "$BISHOP_PID" > "$JX_RUN_DIR/bishop.pid"
wait_for_port "bishop(gs)" "$BISHOP_PID" "$JX_BISHOP_GS_PORT" "$JX_LOG_DIR/bishop.log" 30
wait_for_port "bishop(client)" "$BISHOP_PID" "$JX_BISHOP_CLIENT_PORT" "$JX_LOG_DIR/bishop.log" 30

echo "==> [3/3] Khởi động GameServer trên cổng $JX_GS_PORT (đang nạp bản đồ)..."
JX_PUBLIC_HOST="$JX_PUBLIC_HOST" nohup "$BIN_DIR/gameserver" \
    "$JX_SERVER_DATA" \
    "$JX_GS_PORT" \
    "127.0.0.1:$JX_GODDESS_PORT" \
    "127.0.0.1:$JX_BISHOP_GS_PORT" \
    >"$JX_LOG_DIR/gameserver.log" 2>&1 </dev/null &
GS_PID=$!
echo "$GS_PID" > "$JX_RUN_DIR/gameserver.pid"
wait_for_port "gameserver" "$GS_PID" "$JX_GS_PORT" "$JX_LOG_DIR/gameserver.log" "$JX_GS_TIMEOUT" 1
wait_for_log "gameserver" "$GS_PID" "$JX_LOG_DIR/gameserver.log" "bishop: registered as" 30

echo ""
echo "=========================================================="
echo "  JX Online Rust đã sẵn sàng!"
echo "    - Goddess    : 127.0.0.1:$JX_GODDESS_PORT  (pid $GODDESS_PID)"
echo "    - Bishop     : 127.0.0.1:$JX_BISHOP_CLIENT_PORT (client) / $JX_BISHOP_GS_PORT (gs)  (pid $BISHOP_PID)"
echo "    - GameServer : $JX_PUBLIC_HOST:$JX_GS_PORT  (pid $GS_PID)"
echo "    - Logs       : $JX_LOG_DIR/{goddess,bishop,gameserver}.log"
echo "=========================================================="

if [[ "$MODE" == "daemon" ]]; then
    DAEMON_READY=1
    echo "Đang chạy nền. Dùng './start.sh status' để xem hoặc './start.sh stop' để dừng."
    exit 0
fi

if [[ "$MODE" == "client" ]]; then
    echo "==> Đang mở Game Client tới Bishop 127.0.0.1:$JX_BISHOP_CLIENT_PORT..."
    "$BIN_DIR/client" "$JX_CLIENT_DATA" "127.0.0.1:$JX_BISHOP_CLIENT_PORT"
    exit 0
fi

echo "Chạy client ở terminal khác bằng: cargo run -p client"
echo "Nhấn Ctrl+C để dừng toàn bộ dịch vụ."

while true; do
    if ! kill -0 "$GODDESS_PID" 2>/dev/null; then
        echo "LỖI: Goddess đã dừng bất ngờ!" >&2
        tail -n 20 "$JX_LOG_DIR/goddess.log" >&2 || true
        exit 1
    fi
    if ! kill -0 "$BISHOP_PID" 2>/dev/null; then
        echo "LỖI: Bishop đã dừng bất ngờ!" >&2
        tail -n 20 "$JX_LOG_DIR/bishop.log" >&2 || true
        exit 1
    fi
    if ! kill -0 "$GS_PID" 2>/dev/null; then
        echo "LỖI: GameServer đã dừng bất ngờ!" >&2
        tail -n 20 "$JX_LOG_DIR/gameserver.log" >&2 || true
        exit 1
    fi
    sleep 1 &
    wait $! || true
done
