#!/usr/bin/env python3
"""Check the compiled entry points and their source maps in an offline npm pack."""
from __future__ import annotations

import json
from pathlib import Path
import posixpath
import subprocess
import tarfile
import tempfile

PACKAGE = Path(__file__).resolve().parents[1] / "packages/typescript"


def main() -> None:
    with tempfile.TemporaryDirectory(prefix="raster-style-npm-") as directory:
        subprocess.run([
            "npm", "pack", "--offline", "--ignore-scripts", "--silent",
            "--pack-destination", directory, "--cache", str(Path(directory) / "cache"),
        ], cwd=PACKAGE, check=True)
        archive, = Path(directory).glob("*.tgz")
        with tarfile.open(archive, "r:gz") as bundle:
            files = {entry.name: bundle.extractfile(entry).read()
                     for entry in bundle if entry.isfile()}

    manifest = json.loads(files["package/package.json"])
    for entry in ("main", "types"):
        if posixpath.normpath("package/" + manifest[entry]) not in files:
            raise AssertionError(f"Missing package entry: {manifest[entry]}")
    counts = {".js": 0, ".d.ts": 0}
    for path, data in files.items():
        if path.endswith(".test.ts"):
            raise AssertionError(f"Unexpected test source: {path}")
        if not path.startswith("package/dist/") or not path.endswith(tuple(counts)):
            continue
        map_path = path + ".map"
        if not data.rstrip().endswith(("//# sourceMappingURL=" + posixpath.basename(map_path)).encode()):
            raise AssertionError(f"Missing map reference: {path}")
        mapping = json.loads(files[map_path])
        if mapping["file"] != posixpath.basename(path) or not mapping["sources"]:
            raise AssertionError(f"Invalid map: {map_path}")
        for source in mapping["sources"]:
            target = posixpath.normpath(posixpath.join(
                posixpath.dirname(path), mapping.get("sourceRoot", ""), source,
            ))
            if target not in files or not target.startswith("package/src/"):
                raise AssertionError(f"Missing map source: {map_path} -> {target}")
        counts[".js" if path.endswith(".js") else ".d.ts"] += 1
    if not all(counts.values()):
        raise AssertionError("Expected both JavaScript and declaration maps")
    print(f"Verified packaged source maps: {counts}")


if __name__ == "__main__":
    main()
