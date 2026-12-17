set -eu -o pipefail

cargo_manifest='[package]
name = "rust-part"
version = "1.0.0"
description = "the rust part"
'

make_repo() {
  mkdir "$1"
  cd "$1"

  git init -q

  # BOTH NAME AND EMAIL ARE NEEDED FOR RECOGNITION
  git config --local --add "committer.name" "onefetch-committer-name"
  git config --local --add "committer.email" "onefetch-committer-email@onefetch.com"

  git remote add origin https://github.com/user/repo.git

  git checkout -b main
}

make_repo single_manifest
echo "$cargo_manifest" > Cargo.toml
git add Cargo.toml
git commit -q -m c1
cd ..

make_repo multiple_manifests
echo "$cargo_manifest" > Cargo.toml
echo '{ "name": "web-part", "version": "2.0.0", "description": "the web part" }' > package.json
git add Cargo.toml package.json
git commit -q -m c1
