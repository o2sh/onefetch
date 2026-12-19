set -eu -o pipefail

mkdir zero_epoch_tagged_repo
cd zero_epoch_tagged_repo

git init -q
git config --local --add "committer.name" "onefetch-committer-name"
git config --local --add "committer.email" "onefetch-committer-email@onefetch.com"
git config --local --add "user.name" "onefetch-author-name"
git config --local --add "user.email" "onefetch-author-email@onefetch.com"

touch code.rs
git add code.rs
GIT_AUTHOR_DATE="@0 +0000" GIT_COMMITTER_DATE="@0 +0000" git commit -q -m c1
git tag v1
