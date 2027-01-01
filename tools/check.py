# SPDX-FileCopyrightText: 2027 stringwright
# SPDX-License-Identifier: GPL-3.0-or-later

"""Check the package as an external consumer, then stage a verified release on request."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
CARGO = ["--locked", "--offline"]


def run(*args, cwd=ROOT):
    subprocess.run(args, cwd=cwd, check=True)


def output(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def verify_manifest(release):
    metadata = json.loads(output("cargo", "metadata", *CARGO, "--format-version", "1"))
    require(len(metadata["packages"]) == 1, "The library must build independently")
    package = metadata["packages"][0]
    require(not package["dependencies"], "Unexpected dependency")
    require(package["license"] == "GPL-3.0-or-later", "Review the package license")
    require(all("custom-build" not in t["kind"] for t in package["targets"]), "Unexpected build script")
    require(package["name"] == "diapason", "Unexpected package name")
    version = package["version"]
    if release:
        require(not output("git", "status", "--porcelain"), "Release requires a clean checkout")
        if os.getenv("GITHUB_REF_TYPE") == "tag":
            require(os.getenv("GITHUB_REF_NAME") == f"v{version}", "Tag and package version differ")
    return Path(metadata["target_directory"]), f"diapason-{version}"


def check_guides(package, consumer):
    for guide in (package / "README.md", package / "API.md", package / "CHANGELOG.md", package / "SECURITY.md",
                  package / "RELEASING.md", *package.glob("docs/*.md")):
        text = guide.read_text(encoding="utf-8")
        for link in re.findall(r'(?:\]\(|href=")([^)"]+)', text):
            if link.startswith(("https://", "#")):
                continue
            path = (guide.parent / link.split("#")[0]).resolve()
            require(path.is_relative_to(package) and path.is_file(), f"Broken link in {guide.name}: {link}")
        snippets = re.findall(r"```rust\n(.*?)\n```", text, re.S)
        for index, code in enumerate(snippets):
            path = consumer / "src" / "bin" / f"{guide.stem.lower()}_{index}.rs"
            path.write_text("fn main() {\n" + code + "\n}\n", encoding="utf-8")
    require(any((consumer / "src/bin").glob("*.rs")), "Missing guide examples")


def check_consumer(archive, name):
    with tempfile.TemporaryDirectory(prefix="diapason-") as directory:
        root = Path(directory).resolve()
        package = root / name
        with tarfile.open(archive, "r:gz") as source:
            for entry in source:
                target = (root / entry.name).resolve()
                require(entry.isfile() and target.is_relative_to(package), "Unexpected archive entry")
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(source.extractfile(entry).read())
        require((package / "cases/revisions.tsv").read_bytes() == (ROOT / "cases/revisions.tsv").read_bytes(),
                "The archive and checkout have different cases")
        run("cargo", "test", "--offline", "--locked", cwd=package)
        consumer = root / "consumer"
        (consumer / "src/bin").mkdir(parents=True)
        guide = (package / "README.md").read_text(encoding="utf-8")
        example = re.search(r"```toml\n(.*?)\n```", guide, re.S).group(1)
        version = name.removeprefix("diapason-")
        require(tomllib.loads(example)["dependencies"] == {"diapason": {
            "git": "https://github.com/tonewright/diapason", "tag": f"v{version}"}},
                "The README installs another version")
        require(f"\n## {version}\n" in (package / "CHANGELOG.md").read_text(encoding="utf-8"),
                "The changelog has no entry for this version")
        manifest = '[package]\nname = "reader"\nversion = "0.0.0"\nedition = "2024"\n'
        (consumer / "Cargo.toml").write_text(
            f'{manifest}[dependencies]\ndiapason = {{ path = "../{name}" }}\n', encoding="utf-8")
        check_guides(package, consumer)
        run("cargo", "generate-lockfile", "--offline", cwd=consumer)
        for example in sorted((consumer / "src/bin").glob("*.rs")):
            run("cargo", "run", *CARGO, "--bin", example.stem, cwd=consumer)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--release", action="store_true", help="require a clean checkout and stage release files")
    args = parser.parse_args()
    target, name = verify_manifest(args.release)
    run("cargo", "package", *CARGO, *([] if args.release else ["--allow-dirty"]))
    archive = target / "package" / (name + ".crate")
    check_consumer(archive, name)
    if args.release:
        destination = target / "distribution" / name
        destination.mkdir(parents=True, exist_ok=True)
        lines = []
        for source in (archive, ROOT / "cases/revisions.tsv"):
            copied = Path(shutil.copyfile(source, destination / source.name))
            lines.append(f"{hashlib.sha256(copied.read_bytes()).hexdigest()}  {copied.name}\n")
        (destination / "SHA256SUMS").write_text("".join(lines), encoding="ascii", newline="\n")


if __name__ == "__main__":
    main()
