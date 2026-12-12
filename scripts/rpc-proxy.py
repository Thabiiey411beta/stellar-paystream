#!/usr/bin/env python3
"""Loopback reverse proxy for the Stellar testnet Soroban RPC.

Some sandboxed environments route egress through an HTTP proxy that
curl respects but the stellar CLI's HTTP client does not. This
forwards 127.0.0.1:26660 -> https://soroban-testnet.stellar.org via
a curl subprocess (which honours the proxy environment), so the CLI
can use --rpc-url http://127.0.0.1:26660.

Usage: python3 scripts/rpc-proxy.py [port] [upstream]
"""
import subprocess
import sys
from http.server import BaseHTTPRequestHandler, HTTPServer

PORT = int(sys.argv[1]) if len(sys.argv) > 1 else 26660
UPSTREAM = sys.argv[2] if len(sys.argv) > 2 else "https://soroban-testnet.stellar.org"


class Handler(BaseHTTPRequestHandler):
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        try:
            proc = subprocess.run(
                [
                    "curl", "-s", "-X", "POST", UPSTREAM,
                    "-H", "Content-Type: application/json",
                    "--data-binary", "@-",
                ],
                input=body,
                capture_output=True,
                timeout=60,
            )
            data = proc.stdout
            status = 200 if proc.returncode == 0 and data else 502
            if status == 502:
                data = b'{"error":"proxy upstream failure"}'
        except Exception:
            status, data = 502, b'{"error":"proxy upstream failure"}'
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *args):
        pass


if __name__ == "__main__":
    print(f"rpc-proxy 127.0.0.1:{PORT} -> {UPSTREAM}", flush=True)
    HTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
