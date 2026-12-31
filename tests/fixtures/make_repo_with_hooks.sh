set -eu -o pipefail

mkdir repo_with_hooks
cd repo_with_hooks

git init -q
git checkout -b main

echo 'fn main() {}' > main.rs
mkdir .github
echo 'echo ci' > .github/ci.sh
git add .
git commit -q -m c1

# What `git lfs install` leaves behind
mkdir -p .git/hooks
printf '#!/bin/sh\ngit lfs pre-push "$@"\n' > .git/hooks/pre-push
