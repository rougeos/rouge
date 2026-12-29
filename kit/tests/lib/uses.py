"""The stand-in of the permissions service for who records (T110), for the checks of the menu bar and of
the locked screen."""
import json, os, socket, threading


class FakeUses:
    """The permissions service (com.rougeos.Permissions) as far as the bar asks it, on the session's own
    socket for it: `tell(uses)` answers every follower, and `tell(None)` closes their connections and
    those made meanwhile. `followers` holds the connections that follow."""

    def __init__(self, runtime):
        self.path = os.path.join(runtime, "rouge-permissions", "questions")
        os.makedirs(os.path.dirname(self.path), exist_ok=True)
        if os.path.exists(self.path):
            raise RuntimeError("a permissions service's socket is there already, and is not this test's: " + self.path)
        self.uses, self.followers, self.lock = [], [], threading.Lock()
        self.server = socket.socket(socket.AF_UNIX)
        self.server.bind(self.path)
        self.server.listen()
        threading.Thread(target=self.accept, args=(self.server,), daemon=True).start()

    def stop(self):
        if self.server is not None:
            self.server.shutdown(socket.SHUT_RDWR)
            self.server.close()
            self.server = None
            os.remove(self.path)
            self.tell(None)

    def accept(self, server):
        while True:
            try:
                connection, _ = server.accept()
            except OSError:
                return
            threading.Thread(target=self.serve, args=(connection,), daemon=True).start()

    def serve(self, connection):
        text = b""
        while not text.endswith(b"\0"):
            got = connection.recv(4096)
            if not got:
                return
            text += got
        if json.loads(text[:-1])["method"] != "com.rougeos.Permissions.Uses":
            connection.sendall(json.dumps({"error": "org.varlink.service.MethodNotFound", "parameters": {}}).encode() + b"\0")
            return
        with self.lock:
            if self.uses is None:
                connection.shutdown(socket.SHUT_RDWR)
                return
            self.followers.append(connection)
            self.answer(connection)

    def answer(self, connection):
        try:
            connection.sendall(json.dumps({"parameters": {"uses": self.uses}, "continues": True}).encode() + b"\0")
        except OSError:
            self.followers.remove(connection)

    def tell(self, uses):
        with self.lock:
            self.uses = uses
            for connection in list(self.followers):
                if uses is None:
                    connection.shutdown(socket.SHUT_RDWR)
                    self.followers.remove(connection)
                else:
                    self.answer(connection)
