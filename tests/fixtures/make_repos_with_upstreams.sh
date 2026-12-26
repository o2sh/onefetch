set -eu -o pipefail

make_repo() {
  mkdir "$1"
  cd "$1"

  git init -q
  git remote add origin https://github.com/user/repo.git
  git checkout -b topic
  touch code.rs
  git add code.rs
  git commit -q -m c1
}

# Like `git checkout -b topic origin/main`
make_repo upstream_with_another_name
git update-ref refs/remotes/origin/main HEAD
git branch -q --set-upstream-to=origin/main
cd ..

make_repo no_upstream
git config push.default current
cd ..
