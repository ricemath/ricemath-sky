"""Install a matching Java 25 JDK on release runners (never called by the offline gate)."""

import json
import os
import pathlib
import platform
import subprocess
import tarfile
import urllib.request
import zipfile

system = {"Linux": "linux", "Darwin": "mac", "Windows": "windows"}[platform.system()]
arch = {"amd64": "x64", "x86_64": "x64", "arm64": "aarch64", "aarch64": "aarch64"}[
    platform.machine().lower()
]
root = pathlib.Path(os.environ["RUNNER_TEMP"]) / "sky-jdk"
root.mkdir(exist_ok=True)
# Select a release through the provider's metadata, and verify its checksum before extraction.
url = f"https://api.adoptium.net/v3/assets/latest/25/hotspot?architecture={arch}&image_type=jdk&os={system}"
with urllib.request.urlopen(url, timeout=60) as response:
    package = json.load(response)[0]["binary"]["package"]
archive = root / package["name"]
with urllib.request.urlopen(package["link"], timeout=120) as response:
    archive.write_bytes(response.read())
import hashlib

if hashlib.sha256(archive.read_bytes()).hexdigest() != package["checksum"]:
    raise SystemExit("JDK checksum mismatch")
if system == "windows":
    with zipfile.ZipFile(archive) as packed:
        packed.extractall(root)
else:
    with tarfile.open(archive) as packed:
        packed.extractall(root, filter="data")
java = next(root.rglob("java.exe" if system == "windows" else "java"))
home = java.parent.parent
with pathlib.Path(os.environ["GITHUB_ENV"]).open("a") as output:
    output.write(f"JAVA_HOME={home}\n")
with pathlib.Path(os.environ["GITHUB_PATH"]).open("a") as output:
    output.write(f"{home / 'bin'}\n")
subprocess.run([str(java), "-version"], check=True)
