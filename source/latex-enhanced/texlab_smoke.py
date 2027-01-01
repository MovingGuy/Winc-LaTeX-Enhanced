"""Optional developer probe for the server declared in winc.latex."""

import json
import subprocess
import threading
from pathlib import Path


def probe(server):
    root = Path(__file__).resolve().parent / "example"
    main = root / "main.tex"
    child = root / "chapters" / "intro.tex"

    def send(method, params, request=None):
        message = {"jsonrpc": "2.0", "method": method, "params": params}
        if request is not None:
            message["id"] = request
        body = json.dumps(message).encode()
        server.stdin.write(b"Content-Length: %d\r\n\r\n" % len(body) + body)
        server.stdin.flush()

    def receive(request):
        while True:
            headers = {}
            while line := server.stdout.readline().strip():
                key, value = line.split(b":", 1)
                headers[key.lower()] = value.strip()
            body = json.loads(server.stdout.read(int(headers[b"content-length"])))
            if body.get("id") == request:
                if "error" in body:
                    raise RuntimeError(body["error"])
                return body["result"]

    send("initialize", {"processId": None, "rootUri": root.as_uri(), "capabilities": {}}, 1)
    print(receive(1).get("serverInfo"))
    send("initialized", {})
    for path in (main, child, root / "parts" / "details.tex"):
        document = dict(uri=path.as_uri(), languageId="latex", version=1,
                        text=path.read_text(encoding="utf-8"))
        send("textDocument/didOpen", {"textDocument": document})
    lines = main.read_text(encoding="utf-8").splitlines()
    index = next(i for i, line in enumerate(lines) if "chapters/intro" in line)
    position = dict(line=index, character=lines[index].index("intro") + 1)
    send("textDocument/definition",
         dict(textDocument=dict(uri=main.as_uri()), position=position), 2)
    result = receive(2)
    if not result or not any(item.get("uri", "").endswith("/chapters/intro.tex")
                             for item in (result if isinstance(result, list) else [result])):
        raise RuntimeError(f"Unexpected definition {result}")
    print("main.tex -> chapters/intro.tex OK")
    send("shutdown", None, 3)
    receive(3)
    send("exit", None)
    if server.wait(timeout=5):
        raise RuntimeError("TexLab shutdown failed")


if __name__ == "__main__":
    with subprocess.Popen(["texlab"], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as process:
        timer = threading.Timer(25, process.kill)
        timer.start()
        try:
            probe(process)
        finally:
            timer.cancel()
            if process.poll() is None:
                process.kill()
