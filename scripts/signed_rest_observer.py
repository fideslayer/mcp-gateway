"""Transparent loopback observer: real Registry responses, never fixture replies."""
import http.client
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import threading
from urllib.parse import urlsplit


class RegistryObserver:
    def __init__(self, upstream):
        target = urlsplit(upstream)
        assert target.hostname is not None
        hostname = target.hostname
        self.requests = 0
        self.bearer_seen = False
        observer = self

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, format, *args):
                pass

            def forward(self):
                observer.requests += 1
                observer.bearer_seen |= 'authorization' in self.headers
                length = int(self.headers.get('content-length', '0'))
                if length > 2 * 1024 * 1024:
                    self.send_error(413)
                    return
                connection = http.client.HTTPConnection(hostname, target.port, timeout=15)
                try:
                    connection.request(self.command, self.path, self.rfile.read(length),
                                       dict(self.headers))
                    response = connection.getresponse()
                    body = response.read(2 * 1024 * 1024 + 1)
                    assert len(body) <= 2 * 1024 * 1024
                    self.send_response(response.status)
                    self.send_header('content-type', response.getheader('content-type', 'application/json'))
                    self.send_header('content-length', str(len(body)))
                    self.end_headers()
                    self.wfile.write(body)
                finally:
                    connection.close()

            do_GET = do_POST = do_PATCH = do_DELETE = do_PUT = forward

        self.server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.url = 'http://127.0.0.1:' + str(self.server.server_port)

    def close(self):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=5)

    def verify(self):
        assert self.requests > 0, 'Gateway never reached real Registry observer'
        assert not self.bearer_seen, 'Gateway forwarded Authorization to Registry'
        print('PASS real Gateway network boundary: no Authorization forwarded', flush=True)
