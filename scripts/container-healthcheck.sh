#!/usr/bin/env bash
set -euo pipefail
for port in "${JX_GODDESS_PORT:-5001}" "${JX_BISHOP_CLIENT_PORT:-5622}" \
            "${JX_BISHOP_GS_PORT:-5632}" "${JX_GS_PORT:-6666}"; do
    (exec 3<>"/dev/tcp/127.0.0.1/$port" && exec 3>&-) 2>/dev/null || exit 1
done
