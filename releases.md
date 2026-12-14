# Releases

## Unreleased

- Add `StreamBuffer`, a reusable contiguous buffer for a sequential byte source, with owned loans of its room for completion-based reads; `SharedBytes`, bytes shared without copying; and `SharedBytesList`, an ordered list of them for vectored writes. Pooled storage splits base-scheduler's pool leases, so this requires `base-scheduler` 0.6.8.
