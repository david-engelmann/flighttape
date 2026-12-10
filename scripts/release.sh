#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'USAGE'
Usage:
  scripts/release.sh --check
  scripts/release.sh <version> [--tag] [--push]

Modes:
  --check            Verify all 8 version homes match, run codepoint/asset/fmt/clippy/test gates.
  <version>          Update all 8 version homes to X.Y.Z, refresh lockfiles/assets, and run gates.
  --tag              Create annotated git tag v<version> after committing version bump (if any).
  --push             Push commit and tag v<version> to origin (implies --tag).
USAGE
}

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

CHECK_ONLY=0
DO_TAG=0
DO_PUSH=0
VERSION=""

for arg in "$@"; do
  case "$arg" in
    --check)
      CHECK_ONLY=1
      ;;
    --tag)
      DO_TAG=1
      ;;
    --push)
      DO_TAG=1
      DO_PUSH=1
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    -*)
      echo "error: unknown flag $arg" >&2
      usage >&2
      exit 2
      ;;
    *)
      if [[ -n "$VERSION" ]]; then
        echo "error: unexpected extra argument $arg" >&2
        usage >&2
        exit 2
      fi
      VERSION="${arg#v}"
      ;;
  esac
done

verify_version_parity() {
  python3 - <<'PY'
import json
import pathlib
import re

def cargo_ver(path: str) -> str:
    m = re.search(r'^version\s*=\s*"([^"]+)"', pathlib.Path(path).read_text(encoding="utf-8"), re.M)
    assert m is not None, f"missing version in {path}"
    return m.group(1)

ver = cargo_ver("Cargo.toml")
pg_ver = cargo_ver("playground/Cargo.toml")
assert pg_ver == ver, f"playground/Cargo.toml version {pg_ver} != {ver}"

for path in (
    ".claude-plugin/plugin.json",
    ".codex-plugin/plugin.json",
    ".cursor-plugin/plugin.json",
    "gemini-extension.json",
):
    doc = json.loads(pathlib.Path(path).read_text(encoding="utf-8"))
    assert doc["version"] == ver, f"{path} version {doc['version']} != {ver}"

cit = pathlib.Path("CITATION.cff").read_text(encoding="utf-8")
m_cit = re.search(r'^version:\s*"?([^"\n]+)"?', cit, re.M)
assert m_cit and m_cit.group(1).strip() == ver, "CITATION.cff version mismatch"

assets_py = pathlib.Path("scripts/media/render_assets.py").read_text(encoding="utf-8")
m_py = re.search(r'^VERSION\s*=\s*"([^"]+)"', assets_py, re.M)
assert m_py and m_py.group(1) == ver, "scripts/media/render_assets.py VERSION mismatch"

print(f"version parity OK: {ver} (8 manifests)")
PY
}

run_gates() {
  python3 scripts/codepoint_scan.py
  python3 scripts/media/render_assets.py --check
  cargo fmt --check
  cargo clippy --all-targets -- -D warnings
  cargo test --locked
  cargo test --manifest-path playground/Cargo.toml --locked
}

if [[ "$CHECK_ONLY" -eq 1 ]]; then
  if [[ -n "$VERSION" ]]; then
    echo "error: --check cannot be combined with a target version" >&2
    exit 2
  fi
  verify_version_parity
  run_gates
  exit 0
fi

if [[ -z "$VERSION" ]]; then
  echo "error: specify --check or a version (e.g. 1.0.0)" >&2
  usage >&2
  exit 2
fi

if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]]; then
  echo "error: version '$VERSION' is not valid semver X.Y.Z" >&2
  exit 2
fi

if [[ -n "$(git status --porcelain)" ]]; then
  echo "error: working tree is not clean; commit or stash changes before releasing" >&2
  exit 1
fi

CURRENT_VER="$(python3 -c 'import pathlib, re; print(re.search(r"^version\s*=\s*\"([^\"]+)\"", pathlib.Path("Cargo.toml").read_text(), re.M).group(1))')"

if [[ "$VERSION" != "$CURRENT_VER" ]]; then
  python3 - "$VERSION" <<'PY'
import json
import pathlib
import re
import sys

new_ver = sys.argv[1]

for cargo_path in ("Cargo.toml", "playground/Cargo.toml"):
    p = pathlib.Path(cargo_path)
    text = p.read_text(encoding="utf-8")
    updated, count = re.subn(r'^(version\s*=\s*")([^"]+)(")', rf'\g<1>{new_ver}\3', text, count=1, flags=re.M)
    assert count == 1, f"failed to update version in {cargo_path}"
    p.write_text(updated, encoding="utf-8")

for json_path in (
    ".claude-plugin/plugin.json",
    ".codex-plugin/plugin.json",
    ".cursor-plugin/plugin.json",
    "gemini-extension.json",
):
    p = pathlib.Path(json_path)
    doc = json.loads(p.read_text(encoding="utf-8"))
    doc["version"] = new_ver
    p.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")

cit_p = pathlib.Path("CITATION.cff")
cit_text = cit_p.read_text(encoding="utf-8")
cit_updated, cit_count = re.subn(r'^(version:\s*"?)([^"\n]+)("?)', rf'\g<1>{new_ver}\3', cit_text, count=1, flags=re.M)
assert cit_count == 1, "failed to update CITATION.cff"
cit_p.write_text(cit_updated, encoding="utf-8")

assets_p = pathlib.Path("scripts/media/render_assets.py")
assets_text = assets_p.read_text(encoding="utf-8")
assets_updated, assets_count = re.subn(r'^(VERSION\s*=\s*")([^"]+)(")', rf'\g<1>{new_ver}\3', assets_text, count=1, flags=re.M)
assert assets_count == 1, "failed to update scripts/media/render_assets.py"
assets_p.write_text(assets_updated, encoding="utf-8")
PY

  cargo update -p flighttape
  cargo update --manifest-path playground/Cargo.toml -p flighttape-playground
  cargo build --release --locked
  python3 scripts/media/render_assets.py
fi

verify_version_parity
run_gates

if [[ -n "$(git status --porcelain)" ]]; then
  git add -A
  git commit -m "chore(release): prepare v${VERSION}"
fi

if [[ "$DO_TAG" -eq 1 ]]; then
  if git rev-parse "refs/tags/v${VERSION}" >/dev/null 2>&1; then
    echo "tag v${VERSION} already exists locally"
  else
    git tag -a "v${VERSION}" -m "v${VERSION}"
    echo "created annotated tag v${VERSION}"
  fi
fi

if [[ "$DO_PUSH" -eq 1 ]]; then
  branch="$(git rev-parse --abbrev-ref HEAD)"
  git push origin "$branch"
  git push origin "refs/tags/v${VERSION}"
  echo "pushed $branch and tag v${VERSION}"
fi
