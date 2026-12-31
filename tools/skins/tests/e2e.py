#!/usr/bin/env python3
"""The real program without a screen (`reborn --headless`) with the published store on a local web server.

  cargo build --bin reborn && python3 tools/skins/tests/e2e.py      (about 15 seconds)
"""
import functools
import http.server
import json
import os
import shutil
import socket
import subprocess
import tempfile
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


class Server(http.server.SimpleHTTPRequestHandler):
    slow = False

    def log_message(self, *_):
        pass

    def copyfile(self, source, out):
        try:
            while part := source.read(4096):
                out.write(part)
                if Server.slow and ".tar.gz" in self.path:
                    time.sleep(0.1)
        except (BrokenPipeError, ConnectionResetError):
            pass


class Player:
    def __init__(self, work: Path, address: str):
        self.data, self.music, self.address = work / "data", work / "storage", address
        self.music.mkdir(exist_ok=True)
        self.socket = work / "run/control.sock"
        self.process = None

    def start(self) -> None:
        self.socket.unlink(missing_ok=True)
        command = [ROOT / "target/debug/reborn", "--headless", "--data-dir", self.data, "--socket", self.socket,
                   "--music-dir", self.music, "--fixtures", ROOT / "assets/fixtures"]
        self.process = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                                        env=os.environ | {"REBORN_SKIN_STORE": self.address})
        self.until(lambda: self.socket.exists() and self.ask("status"))

    def stop(self, kill=False) -> None:
        self.process.kill() if kill else self.process.terminate()
        self.process.wait(20)

    def ask(self, op: str, **more):
        with socket.socket(socket.AF_UNIX) as line:
            line.settimeout(10)
            line.connect(str(self.socket))
            line.sendall(json.dumps({"version": 1, "id": 1, "command": {"op": op, **more}}).encode() + b"\n")
            line.shutdown(socket.SHUT_WR)
            data = b""
            while part := line.recv(65536):
                data += part
        answer = json.loads(data)
        if not answer["ok"]:
            raise RuntimeError(answer["error"])
        return answer["result"]

    def store(self, request=None):
        return self.ask("store", request=request)

    @staticmethod
    def until(check, seconds=15):
        end = time.time() + seconds
        while time.time() < end:
            try:
                if result := check():
                    return result
            except OSError:
                pass
            time.sleep(0.05)
        raise AssertionError("it took too long")

    def finish(self, request) -> dict:
        self.store(request)
        return self.until(lambda: (s := self.store()) and not s["busy"] and s)

    def own(self, skin):
        return next((o for o in self.store()["own"] if o["id"] == skin), None)


def main() -> None:
    work = Path(tempfile.mkdtemp(prefix="skin-e2e-"))
    site = work / "site"
    shutil.copytree(ROOT / "site/skins/store", site)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Server, directory=site))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    player = Player(work, f"http://127.0.0.1:{server.server_port}/")
    skins = player.music / "Skins"
    try:
        player.start()
        player.store("open")
        state = player.until(lambda: (s := player.store())["list"] == "Ready" and s)
        print("list:", len(state["skins"]), "skins")

        player.finish({"install": "neon"})
        assert (skins / "neon/skin.json").is_file() and (skins / "neon/store.json").is_file()
        used = player.ask("theme", id="neon")
        assert used["active"]["id"] == "neon" and used["active"]["name"] == "Neon Night", used
        print("downloaded and used:", used["active"]["name"])

        Server.slow = True
        player.store({"install": "paper"})
        time.sleep(0.6)
        assert player.store()["busy"]
        player.stop(kill=True)
        assert not (skins / "paper").exists()
        player.start()
        assert player.ask("theme")["active"]["id"] == "neon", "the chosen skin is back after the start"
        player.store("open")
        player.until(lambda: "paper" in player.store()["skins"])
        player.store({"install": "paper"})
        time.sleep(0.5)
        player.finish("cancel")
        assert not (skins / "paper").exists()
        Server.slow = False
        print("a killed and a cancelled download leave nothing")

        (skins / "neon/notes.txt").write_text("mine")
        player.ask("theme")
        player.until(lambda: (player.own("neon") or {}).get("edited"))
        player.finish({"remove": "neon"})
        assert not (skins / "neon").exists() and player.ask("theme")["theme"] == ""
        print("changes are seen; removed, and Reborn's own look is back")

        for path in site.glob("paper/*.tar.gz"):
            data = bytearray(path.read_bytes())
            data[len(data) // 2] ^= 1
            path.write_bytes(data)
        state = player.finish({"install": "paper"})
        assert "damaged" in state["notice"] and not (skins / "paper").exists(), state
        (site / "catalog.signed").write_bytes((site / "catalog.signed").read_bytes().replace(b"Neon", b"Evil"))
        (player.data / "cache/skin-store.signed").unlink()
        player.stop()
        player.start()
        player.store("open")
        state = player.until(lambda: isinstance((s := player.store())["list"], dict) and s)
        assert not state["skins"], state
        print("changed files are refused:", state["list"])

        shutil.copytree(ROOT / "skins/mono", skins / "mono")
        player.ask("theme", id="mono")
        for _ in range(2):
            player.stop(kill=True)
            player.start()
            assert player.ask("theme")["active"], "used while it may be innocent"
        player.stop(kill=True)
        player.start()
        assert player.ask("theme")["active"] is None
        assert player.ask("theme", id="mono")["active"]["id"] == "mono"
        print("a skin that ends two starts is held back until it is chosen again")
    finally:
        if player.process and player.process.poll() is None:
            player.process.kill()
            player.process.wait()
        server.shutdown()
        shutil.rmtree(work)


if __name__ == "__main__":
    main()
