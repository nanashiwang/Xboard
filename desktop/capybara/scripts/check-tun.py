"""Transport smoke test for disposable runners. No external destination or account is used."""
import json
from pathlib import Path
import secrets
import socket
import socketserver
import struct
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request

TARGET = ("198.51.100.39", 23456)
LOCAL = "127.0.0.1"
TOKEN = secrets.token_bytes(16)
DEST = socket.inet_aton(TARGET[0]) + struct.pack("!H", TARGET[1])


class SelectedNode(socketserver.StreamRequestHandler):
    """Only answer the reserved test destination, with an identifiable response."""

    def handle(self):
        self.connection.settimeout(10)
        version, methods = self.rfile.read(2)
        assert version == 5 and 0 in self.rfile.read(methods)
        self.wfile.write(b"\x05\x00")
        version, op, _, kind = self.rfile.read(4)
        assert version == 5 and kind == 1
        destination = self.rfile.read(6)
        if op == 1:
            assert destination == DEST
            self.wfile.write(b"\x05\x00\x00\x01" + bytes(6))
            assert self.rfile.read(len(TOKEN)) == TOKEN
            self.wfile.write(b"T" + TOKEN)
        else:
            assert op == 3
            with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as relay:
                relay.bind((LOCAL, 0))
                relay.settimeout(10)
                self.wfile.write(b"\x05\x00\x00\x01" + socket.inet_aton(LOCAL)
                                 + struct.pack("!H", relay.getsockname()[1]))
                packet, sender = relay.recvfrom(512)
                assert packet == b"\0\0\0\1" + DEST + TOKEN
                relay.sendto(packet[:-len(TOKEN)] + b"U" + TOKEN, sender)
                self.rfile.read(1)


def port():
    with socket.socket() as sock:
        sock.bind((LOCAL, 0))
        return sock.getsockname()[1]


def mac_launcher():
    # Exercise the shipping descriptor handoff as the ordinary runner user. sudo substitutes
    # for the interactive Apple dialog. Scope routes and DNS to the fixture on the CI host.
    path = Path(__file__).resolve().parents[1] / "src-tauri/src/tun-macos.rb"
    source = path.read_text()
    source = source.replace("Process.spawn('/usr/bin/osascript', '-e', authorize, setup, path)",
                            "Process.spawn('/usr/bin/sudo', '-n', '/usr/bin/ruby', '--disable-gems', '-e', setup, '--', path)")
    for old, new in [("'0.0.0.0/1'", "'198.51.100.0/25'"), ("'128.0.0.0/1'", "'198.51.100.128/25'"),
                     ("'::/1'", "'2001:db8::/127'"), ("'8000::/1'", "'2001:db8::2/127'"),
                     (r'SupplementalMatchDomains * \"\"', "SupplementalMatchDomains * capybara.invalid")]:
        source = source.replace(old, new)
    return ["/usr/bin/ruby", "--disable-gems", "-e", source, "--"]


def main():
    binary = str(Path(sys.argv[1]).resolve())
    api = port()
    secret = secrets.token_hex(16)
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))

    def config_request(method="GET", body=None):
        req = urllib.request.Request(f"http://{LOCAL}:{api}/configs", method=method,
                                     data=None if body is None else json.dumps(body).encode(),
                                     headers={"Authorization": "Bearer " + secret,
                                              "Content-Type": "application/json"})
        with opener.open(req, timeout=3) as response:
            data = response.read()
            return json.loads(data) if data else None

    with tempfile.TemporaryDirectory() as work, socketserver.ThreadingTCPServer((LOCAL, 0), SelectedNode) as node:
        node.daemon_threads = True
        threading.Thread(target=node.serve_forever, daemon=True).start()
        config = json.load(sys.stdin)
        config["external-controller"] = f"{LOCAL}:{api}"
        config["mixed-port"] = port()
        config["secret"] = secret
        config["proxies"][0]["port"] = node.server_address[1]
        config["tun"]["route-address"] = ["198.51.100.0/24", "2001:db8::/126"]
        config["log-level"] = "info"
        path = Path(work) / "config.json"
        path.write_text(json.dumps(config))
        launcher = mac_launcher() if sys.platform == "darwin" else []
        with subprocess.Popen([*launcher, binary, "-d", work, "-f", str(path)]) as core:
            try:
                deadline = time.monotonic() + 30
                while time.monotonic() < deadline and core.poll() is None:
                    try:
                        if config_request()["tun"]["enable"]:
                            break
                    except (OSError, KeyError):
                        pass
                    time.sleep(0.2)
                else:
                    raise AssertionError("TUN listener did not start")
                with socket.create_connection(TARGET, timeout=8) as tcp:
                    tcp.sendall(TOKEN)
                    with tcp.makefile("rb") as stream:
                        assert stream.read(1 + len(TOKEN)) == b"T" + TOKEN
                with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as udp:
                    udp.settimeout(8)
                    udp.sendto(TOKEN, TARGET)
                    assert udp.recvfrom(256) == (b"U" + TOKEN, TARGET)
                config_request("PATCH", {"tun": {"enable": False}})
                assert config_request()["tun"]["enable"] is False
            finally:
                core.kill()
                core.wait(timeout=10)
        # Verify the route/interface owned by this test was released.
        if sys.platform == "darwin":
            route = subprocess.check_output(["/sbin/route", "-n", "get", TARGET[0]], text=True)
            assert "interface: utun" not in route
        elif sys.platform.startswith("linux"):
            assert not Path("/sys/class/net/Capybara").exists()
        print("Unproxied TCP and UDP reached the selected node. TUN released.", flush=True)


if __name__ == "__main__":
    if sys.argv[1:] == ["--serve-node"]:
        # Rust owns the production engine. This process only answers SOCKS5 on loopback.
        with socketserver.ThreadingTCPServer((LOCAL, 0), SelectedNode) as node:
            node.daemon_threads = True
            threading.Thread(target=node.serve_forever, daemon=True).start()
            print(json.dumps({"port": node.server_address[1], "token": list(TOKEN)}), flush=True)
            sys.stdin.buffer.read(1)
    else:
        main()
