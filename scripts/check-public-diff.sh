#!/usr/bin/env bash
# Source-only gate, using Git Bash on Windows and Bash on CI.
set -euo pipefail
base="$1"
head="$2"
commits=$(git rev-list --reverse "$base..$head")
failures=0
token='(gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{30,}|AKIA[A-Z0-9]{16}|sk-[A-Za-z0-9_-]{24,})'
private_key='-----BEGIN (RSA |EC |OPENSSH |DSA )?PRIVATE KEY-----'
private_net='(^|[^0-9])(10\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}|192\.168\.[0-9]{1,3}\.[0-9]{1,3}|172\.(1[6-9]|2[0-9]|3[01])\.[0-9]{1,3}\.[0-9]{1,3})([^0-9]|$)'
private_acceptance='(^|[^A-Za-z0-9_])(local_snapshot_readonly|registry_check|GS_EXISTING_DB|GS_EXCEPTION|GS_BOOK)([^A-Za-z0-9_]|$)'
local_path='([A-Za-z]:\\Users\\[^\\ ]+\\|/home/[^/ ]+/)'
for commit in $commits; do
  parents=$(git rev-list --parents -n 1 "$commit")
  read -r _ parent _rest <<< "$parents"
  if [[ -n "${parent:-}" ]]; then
    paths=$(git diff --name-only --diff-filter=ACMR "$parent" "$commit")
  else
    paths=$(git diff-tree --root --no-commit-id -r --name-only --diff-filter=ACMR "$commit")
  fi
  while IFS= read -r path; do
    [[ -n "$path" ]] || continue
    case "$path" in
      Cargo.toml|Cargo.lock|tauri.conf.json|build.rs|setup.rs|uninstall.rs|setup-ui.ps1|uninstall-ui.ps1|package.ps1|build-local.ps1|brand.ps1|brand.rc|.gitignore|.gitattributes|README.md|LICENSE|SECURITY.md|CONTRIBUTING.md|CODE_OF_CONDUCT.md|TESTS.md|CHANGELOG.md|.github/pull_request_template.md|.githooks/pre-push) ;;
      icons/cahan.svg|icons/icon.ico|icons/mark.png|ui/brand.png) continue;;
      src/*.rs|src/*.sql|ui/*.js|ui/*.css|ui/*.html|scripts/*.py|scripts/*.sh|scripts/*.md|.github/*.yml|.github/*.yaml) ;;
      *) printf 'BLOCK %s: unapproved file\n' "$path"; failures=$((failures+1)); continue;;
    esac
    case "$path" in */private/*|*/secrets/*|*/fixtures-real/*|*/data/*|*/backup/*|*/archives/*)
      printf 'BLOCK %s: protected path\n' "$path"; failures=$((failures+1)); continue;;
    esac
    if [[ -n "${parent:-}" ]]; then
      patch=$(git diff --no-ext-diff --unified=0 "$parent" "$commit" -- "$path")
    else
      patch=$(git show --format= --no-ext-diff --unified=0 "$commit" -- "$path")
    fi
    row=0
    while IFS= read -r line; do
      if [[ "$line" =~ ^@@.*\ \+([0-9]+) ]]; then row=${BASH_REMATCH[1]}; continue; fi
      [[ "$line" == +* && "$line" != +++* ]] || continue
      added="${line:1}"
      rule=""
      if [[ "$added" =~ $token ]]; then rule=credential-token
      elif [[ "$added" =~ $private_key ]]; then rule=private-key
      elif [[ "$added" =~ $private_net ]]; then rule=private-network
      elif [[ "$added" =~ $local_path ]]; then
        case "$path:$added" in
          scripts/check-public-diff.sh:local_path=*|scripts/check_public_diff.py:*'"local-home-path":'*) ;;
          *) rule=local-path;;
        esac
      elif [[ "$added" =~ $private_acceptance ]]; then
        case "$path:$added" in
          scripts/check-public-diff.sh:private_acceptance=*|scripts/check_public_diff.py:*'"private-acceptance":'*) ;;
          *) rule=private-acceptance;;
        esac
      fi
      if [[ -n "$rule" ]]; then printf 'BLOCK %s:%s: %s\n' "$path" "$row" "$rule"; failures=$((failures+1)); fi
      row=$((row+1))
    done <<< "$patch"
  done <<< "$paths"
done
printf 'Source guard: %s flagged location(s).\n' "$failures"
[[ "$failures" -eq 0 ]]
