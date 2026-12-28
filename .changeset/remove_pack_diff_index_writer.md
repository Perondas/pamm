---
lib: major
---

# Removed `PackDiff::write_checksum_index_to_fs`

Applying a diff already stores the checksums. Use `PackIndex::write_checksum_index_to_fs` to write them yourself.
