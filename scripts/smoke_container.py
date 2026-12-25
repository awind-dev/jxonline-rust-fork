#!/usr/bin/env python3
"""Kiểm tra giao thức đăng nhập/lưu nhân vật của cụm container đang chạy.

Chỉ chạy với RoleDB kiểm thử riêng. --create tạo tài khoản/nhân vật mới;
chạy lại không có --create sau restart để kiểm tra dữ liệu lưu bền vững.
Không thay cho kiểm tra giao diện client native.
"""
import argparse
import json
import os
from pathlib import Path
import secrets
import socket


class Session:
    def __init__(self, host, port):
        self.socket = socket.create_connection((host, port), timeout=30)
        self.reader = self.socket.makefile("rb")

    def command(self, line, terminal="ok "):
        self.socket.sendall((line + "\n").encode())
        rows = []
        for _ in range(100000):
            raw = self.reader.readline(1024 * 1024)
            if not raw:
                raise RuntimeError("Server đóng kết nối trước khi trả kết quả")
            row = raw.decode("utf-8").rstrip("\r\n")
            if row.startswith("fail "):
                raise RuntimeError(row)
            rows.append(row)
            if row.startswith(terminal):
                return rows
        raise RuntimeError("Không thấy kết thúc phản hồi")

    def close(self):
        self.reader.close()
        self.socket.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--host", default="127.0.0.1")
    parser.add_argument("--bishop-port", type=int, default=5622)
    parser.add_argument("--state", type=Path, required=True)
    parser.add_argument("--create", action="store_true")
    args = parser.parse_args()
    if args.create:
        suffix = secrets.token_hex(5)
        state = {"account": "smoke" + suffix, "role": "Smoke" + suffix,
                 "password": secrets.token_hex(16)}
        # Exclusive creation preserves previous credentials; never log them.
        descriptor = os.open(args.state, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        with os.fdopen(descriptor, "w") as stream:
            json.dump(state, stream)
    else:
        state = json.loads(args.state.read_text())
    gateway = Session(args.host, args.bishop_port)
    try:
        pong = gateway.command("ping")
        if not any("servers=1" in row for row in pong):
            raise RuntimeError("GameServer chưa đăng ký với Bishop")
        gateway.command(f"login {state['account']} {state['password']}", "ok login ")
        if args.create:
            gateway.command(f"create {state['role']} 1 0 53", "ok create ")
        roles = gateway.command("roles", "ok roles ")
        if not any(row.startswith("role " + state["role"] + " ") for row in roles):
            raise RuntimeError("Không tìm thấy nhân vật trong RoleDB")
        selected = gateway.command("select " + state["role"], "ok select ")
        handoff = next(row.split() for row in selected if row.startswith("handoff "))
        host, port = handoff[1].rsplit(":", 1)
        game = Session(host, int(port))
        try:
            game.command("token " + handoff[2])
            game.command("stats", "ok stats")
            game.command("save", "ok save")
            game.command("quit", "bye")
        finally:
            game.close()
    finally:
        gateway.close()
    print("Đạt: đăng nhập, tìm/chọn nhân vật, handoff GameServer, đọc chỉ số và lưu RoleDB.")


if __name__ == "__main__":
    main()
