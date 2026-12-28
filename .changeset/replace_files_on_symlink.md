---
cli: minor
lib: minor
---

# Replace files on symlink

When pamm tries to create a symlink, it will now replace any existing file at the link path if the file has the same
content as the target. This is useful for cases where a file was previously created at the link path, but now we want to
replace it with a symlink to the target.