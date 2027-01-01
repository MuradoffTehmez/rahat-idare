#!/usr/bin/env python3
"""Conservative source-only gate. Examines every introduced commit, not just HEAD's net diff.
Reports locations, never matching text. Cannot prove that data is non-sensitive.
"""
import re
import subprocess
import sys
from pathlib import PurePosixPath

def git(*args):
    return subprocess.check_output(["git", *args], text=True, encoding="utf-8", errors="replace")

ALLOWED_ROOT = {"Cargo.toml", "Cargo.lock", "tauri.conf.json", "build.rs", "setup.rs",
                "uninstall.rs", "setup-ui.ps1", "uninstall-ui.ps1", "package.ps1", "build-local.ps1", "brand.ps1",
                "brand.rc", ".gitignore", ".gitattributes", "README.md", "LICENSE",
                "SECURITY.md", "CONTRIBUTING.md", "CODE_OF_CONDUCT.md", "TESTS.md", "CHANGELOG.md"}
ALLOWED_EXT = {".rs", ".sql", ".js", ".css", ".html", ".py", ".sh", ".md", ".yml", ".yaml"}
APPROVED_ASSETS = {"icons/cahan.svg", "icons/icon.ico", "icons/mark.png", "ui/brand.png"}
PATTERNS = {
    "credential-token": r"\b(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{30,}|AKIA[A-Z0-9]{16}|sk-[A-Za-z0-9_-]{24,})\b",
    "private-key": r"-----BEGIN (?:RSA |EC |OPENSSH |DSA )?PRIVATE KEY-----",
    "credential-literal": r"""(?i)\b(?:api[_-]?key|client[_-]?secret|access[_-]?token|password|passphrase)\s*[:=]\s*["'][^"'\s]{12,}["']""",
    "private-network": r"\b(?:10\.\d{1,3}\.\d{1,3}\.\d{1,3}|192\.168\.\d{1,3}\.\d{1,3}|172\.(?:1[6-9]|2\d|3[01])\.\d{1,3}\.\d{1,3})\b",
    "local-home-path": r"(?i)(?:[A-Z]:\\Users\\[^\\\s]+\\|/home/[^/\s]+/)",
    "private-acceptance": r"\b(?:local_snapshot_readonly|registry_check|GS_EXISTING_DB|GS_EXCEPTION|GS_BOOK)\b",
}
# Self-referential pattern definitions are not actual credentials or private data.
GUARD = "scripts/check_public_diff.py"

def allowed(path):
    p = PurePosixPath(path)
    if path in ALLOWED_ROOT or path in APPROVED_ASSETS or path == ".githooks/pre-push":
        return True
    return (p.parts[0] in {"src", "ui", "scripts", ".github", ".githooks"}
            and p.suffix in ALLOWED_EXT
            and not any(part.lower() in {"private", "secrets", "fixtures-real", "data", "backup", "archives"} for part in p.parts))

def scan(base, head):
    issues = set()
    commits = git("rev-list", "--reverse", f"{base}..{head}").splitlines()
    for commit in commits:
        parents = git("rev-list", "--parents", "-n", "1", commit).split()
        if len(parents) > 1:
            diff_base = parents[1]
            changed = git("diff", "--name-only", "--diff-filter=ACMR", diff_base, commit).splitlines()
        else:
            diff_base = None
            changed = git("diff-tree", "--root", "--no-commit-id", "-r", "--name-only", "--diff-filter=ACMR", commit).splitlines()
        for path in changed:
            if not allowed(path):
                issues.add((path, 0, "unapproved-file"))
                continue
            if path in APPROVED_ASSETS:
                continue
            diff = (git("diff", "--no-ext-diff", "--unified=0", diff_base, commit, "--", path) if diff_base else git("show", "--format=", "--no-ext-diff", "--unified=0", commit, "--", path))
            line_no = 0
            for line in diff.splitlines():
                match = re.match(r"^@@ .* \+(\d+)(?:,\d+)? @@", line)
                if match:
                    line_no = int(match.group(1))
                elif line.startswith("+") and not line.startswith("+++"):
                    for name, pattern in PATTERNS.items():
                        if name == "private-acceptance" and ((path == GUARD and line[1:].lstrip().startswith('"private-acceptance":')) or (path == "scripts/check-public-diff.sh" and line[1:].startswith("private_acceptance="))):
                            continue
                        if name == "local-home-path" and ((path == GUARD and line[1:].lstrip().startswith('"local-home-path":')) or (path == "scripts/check-public-diff.sh" and line[1:].startswith("local_path="))):
                            continue
                        if re.search(pattern, line[1:]):
                            issues.add((path, line_no, name))
                    line_no += 1
                elif line.startswith(" "):
                    line_no += 1
    for path, line, rule in sorted(issues):
        print(f"BLOCK {path}:{line}: {rule}")
    print(f"Checked {len(commits)} commits; {len(issues)} location(s) flagged.")
    return 1 if issues else 0

if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("Usage: check_public_diff.py BASE HEAD")
    try:
        sys.exit(scan(*sys.argv[1:]))
    except (subprocess.CalledProcessError, ValueError) as exc:
        sys.exit(f"Public-source check could not complete ({type(exc).__name__}); push blocked.")
