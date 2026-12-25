set -eu -o pipefail

mkdir repo_with_pending_changes
cd repo_with_pending_changes

git init -q
git checkout -b main

for file in staged unstaged both removed deleted renamed; do
  echo "$file" > "$file.rs"
done
git add .
git commit -q -m c1

# Staged: 2 modified, 2 added, 1 deleted, 1 renamed
echo change >> staged.rs
echo change >> both.rs
echo added > added.rs
echo "added then modified" > added_then_modified.rs
git add .
git rm -q removed.rs
git mv renamed.rs new_name.rs

# Unstaged: 3 modified, 1 added, 1 deleted
echo change >> unstaged.rs
echo again >> both.rs
echo change >> added_then_modified.rs
echo untracked > untracked.rs
rm deleted.rs
