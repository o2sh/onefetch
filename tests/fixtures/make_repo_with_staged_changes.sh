set -eu -o pipefail

mkdir repo_with_staged_changes
cd repo_with_staged_changes

git init -q
git checkout -b main

for file in staged unstaged both removed deleted renamed; do
  echo "$file" > "$file.rs"
done
git add .
git commit -q -m c1

# Modified: 3
echo change >> staged.rs
git add staged.rs
echo change >> unstaged.rs
echo change >> both.rs
git add both.rs
echo again >> both.rs

# Added: 4, with the new name of the renamed file
echo new > added.rs
git add added.rs
echo new > added_then_modified.rs
git add added_then_modified.rs
echo change >> added_then_modified.rs
echo new > untracked.rs
git mv renamed.rs new_name.rs

# Deleted: 3, with the old name of the renamed file
git rm -q removed.rs
rm deleted.rs
