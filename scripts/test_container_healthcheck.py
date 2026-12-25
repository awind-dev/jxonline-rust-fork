"""Healthcheck phải xác nhận liên kết GS, không chỉ có listener TCP."""
import contextlib
import os
from pathlib import Path
import socketserver
import subprocess
import threading
import unittest


class Listener(socketserver.ThreadingTCPServer):
    allow_reuse_address = True
    daemon_threads = True


class Handler(socketserver.StreamRequestHandler):
    def handle(self):
        self.connection.settimeout(1)
        try:
            line = self.rfile.readline()
            if line == b"ping\n":
                self.wfile.write(self.server.reply)
        except (OSError, TimeoutError):
            pass


class ContainerHealthTests(unittest.TestCase):
    def check_health(self, reply, missing_gs=False):
        with contextlib.ExitStack() as stack:
            ports = []
            for _ in range(4):
                server = stack.enter_context(Listener(("127.0.0.1", 0), Handler))
                server.reply = reply
                thread = threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.01}, daemon=True)
                thread.start()
                stack.callback(server.shutdown)
                ports.append(server.server_address[1])
            if missing_gs:
                unused = socketserver.TCPServer(("127.0.0.1", 0), Handler)
                ports[-1] = unused.server_address[1]
                unused.server_close()
            env = dict(os.environ, **dict(zip(("JX_GODDESS_PORT", "JX_BISHOP_CLIENT_PORT", "JX_BISHOP_GS_PORT", "JX_GS_PORT"), map(str, ports))))
            return subprocess.run(["bash", str(Path(__file__).with_name("container-healthcheck.sh"))],
                                  env=env, capture_output=True, timeout=8).returncode

    def test_listener_without_registered_gameserver_is_unhealthy(self):
        self.assertNotEqual(self.check_health(b"ok pong servers=0 online=0\n"), 0)

    def test_registered_gameserver_and_all_ports_are_healthy(self):
        self.assertEqual(self.check_health(b"ok pong servers=1 online=0\n"), 0)

    def test_wrong_response_is_unhealthy(self):
        self.assertNotEqual(self.check_health(b"fail unavailable\n"), 0)

    def test_missing_gameserver_listener_is_unhealthy(self):
        self.assertNotEqual(self.check_health(b"ok pong servers=1 online=0\n", missing_gs=True), 0)


if __name__ == "__main__":
    unittest.main()
