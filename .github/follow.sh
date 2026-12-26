#!/usr/bin/env bash
# Takes the newest release of the original into this fork, as one commit on top of ours. Stops when
# both have changed the same lines, so nothing of ours is ever overwritten; it ends with 3 then.
#
#   follow.sh <tag, already fetched>
#
# It is a commit of its own rather than a merge, because the token of a workflow may not push commits that
# change workflows, and the original has such. `.github/upstream` says what we have already.
set -euo pipefail
shopt -s inherit_errexit
new=$(git rev-parse --verify "refs/tags/$1^{commit}")

# A merge made by hand counts as well: whichever of the two is newer.
base=$(git merge-base HEAD "$new")
seen=$(cat .github/upstream 2>/dev/null || true)
if [ -n "$seen" ] && git cat-file -e "$seen^{commit}" 2>/dev/null && git merge-base --is-ancestor "$base" "$seen"; then
  base=$seen
fi
if git merge-base --is-ancestor "$new" "$base"; then
  echo "Nothing new: $1 is in here."
  exit 0
fi

# Theirs, but with the workflows left as they were.
index=$(mktemp -u)
theirs=$(
  export GIT_INDEX_FILE=$index
  git read-tree "$new"
  git rm -rfq --cached --ignore-unmatch .github
  git read-tree --prefix=.github/ "$base:.github"
  git commit-tree "$(git write-tree)" -p "$base" -m "$1"
)
rm -f "$index"

if ! out=$(git merge-tree --write-tree --name-only --no-messages --merge-base="$base" HEAD "$theirs"); then
  files=$(tail -n +2 <<< "$out" | paste -sd' ')
  echo "::warning::$1 of the original changes the same lines as this fork, so it was left out. Files: $files"
  exit 3
fi
git read-tree --reset -u "$out"
echo "$new" > .github/upstream
git add .github/upstream
git commit -qm "Take in $1 of the original"
echo "Took in $1."
