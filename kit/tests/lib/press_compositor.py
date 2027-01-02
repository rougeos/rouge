"""A stand-in for the compositor in the checks of the desktop's services: it has only `rouge_press_v1`, by which
a service asks whether the person just pressed something in an app."""
import contextlib, socket, struct, threading

MANAGER = "rouge_press_manager_v1"


class Compositor:
    """Its socket, and `rouge_press_v1`. `pressed`: by app, the token of a press, told once. `gone`: what
    `goes_to` said, as (token, app). With `is_stuck` it reads and answers nothing to `ask`."""

    def __init__(self, path):
        self.pressed, self.asked, self.gone, self.is_stuck = {}, [], [], False
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(str(path))
        self.listener.listen()
        threading.Thread(target=self.accept, daemon=True).start()

    def accept(self):
        with contextlib.suppress(OSError):
            while True:
                connection, _ = self.listener.accept()
                threading.Thread(target=self.serve, args=(connection,), daemon=True).start()

    def serve(self, connection):
        objects, hung = {1: "display"}, False
        def tell(object, event, body=b""):
            connection.sendall(struct.pack("=II", object, (8 + len(body)) << 16 | event) + body)
        def text(value):
            return struct.pack("=I", len(value) + 1) + value + bytes(4 - len(value) % 4)
        def take(size):
            data = b""
            while len(data) < size:
                if not (more := connection.recv(size - len(data))):
                    raise EOFError
                data += more
            return data
        with contextlib.suppress(EOFError, OSError):
            while True:
                object, second = struct.unpack("=II", take(8))
                request, body = second & 0xffff, take((second >> 16) - 8)
                kind = objects.get(object)
                if (kind, request) == ("display", 0):
                    if not hung:
                        id, = struct.unpack("=I", body)
                        tell(id, 0, bytes(4))
                        tell(1, 1, body)
                elif (kind, request) == ("display", 1):
                    id, = struct.unpack("=I", body)
                    objects[id] = "registry"
                    tell(id, 0, struct.pack("=I", 7) + text(MANAGER.encode()) + struct.pack("=I", 2))
                elif (kind, request) == ("registry", 0):
                    objects[struct.unpack("=I", body[-4:])[0]] = "manager"
                elif (kind, request) == ("manager", 2):
                    said, at = [], 0
                    for _ in range(2):
                        size, = struct.unpack_from("=I", body, at)
                        said.append(body[at + 4:at + 4 + size - 1].decode())
                        at += 4 + size + -size % 4
                    self.gone.append(tuple(said))
                elif (kind, request) == ("manager", 1):
                    id, size = struct.unpack("=II", body[:8])
                    app = body[8:8 + size - 1].decode()
                    self.asked.append(app)
                    objects[id] = "answer"
                    if self.is_stuck:
                        hung = True
                    elif (token := self.pressed.pop(app, None)) is not None:
                        tell(id, 0, text(token.encode()))
                    else:
                        tell(id, 1)
