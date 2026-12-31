"""The stores' signing keys and the signed catalogue (crates/reborn-store/src/catalog.rs reads it).

These keys sign skins, and those of tools/apps/ sign apps, each only its own, never a system update. They live outside the repository, readable by the owner
alone; `skins-2026-b` is the spare, to be moved to an offline place.
"""
import json
import os
from pathlib import Path

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey, Ed25519PublicKey

MAGIC = b"y2reborn-skins/1"
FOLDER = Path(os.environ.get("REBORN_SKIN_KEYS", Path.home() / ".local/share/y2reborn/signing"))
KEY_IDS = ("skins-2026-a", "skins-2026-b")


def make_key(key_id: str) -> str:
    """Create the key once; its public half as hex. An existing key is never replaced."""
    path = FOLDER / f"{key_id}.json"
    if not path.exists():
        FOLDER.mkdir(parents=True, exist_ok=True, mode=0o700)
        key = Ed25519PrivateKey.generate()
        record = {"id": key_id, "public": key.public_key().public_bytes_raw().hex(),
                  "private": key.private_bytes_raw().hex()}
        with open(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), "w") as out:
            json.dump(record, out)
    return json.loads(path.read_text())["public"]


def sign(body: bytes, key_id: str = KEY_IDS[0], magic: bytes = MAGIC) -> bytes:
    """The signed file for the catalogue `body` (JSON)."""
    path = FOLDER / f"{key_id}.json"
    if not path.exists():
        raise SystemExit(f"no signing key at {path}")
    key = Ed25519PrivateKey.from_private_bytes(bytes.fromhex(json.loads(path.read_text())["private"]))
    signature = key.sign(magic + b"\n" + body).hex()
    return magic + f" {key_id} {signature}\n".encode() + body


def read(signed: bytes, public: dict[str, str], expected: bytes = MAGIC) -> dict:
    """The catalogue in a signed file, once its signature holds."""
    line, _, body = signed.partition(b"\n")
    magic, key_id, signature = line.decode("ascii").split(" ")
    if magic.encode() != expected or key_id not in public:
        raise ValueError("not a catalogue of this store")
    try:
        Ed25519PublicKey.from_public_bytes(bytes.fromhex(public[key_id])).verify(
            bytes.fromhex(signature), expected + b"\n" + body)
    except InvalidSignature:
        raise ValueError("wrong signature") from None
    return json.loads(body)
