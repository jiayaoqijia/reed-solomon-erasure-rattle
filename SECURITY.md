# Security

This unaudited research project is for experiments with synthetic data. Keep independent backups. Only
the latest revision of `main` receives fixes.

[Report security problems privately](https://github.com/jiayaoqijia/reed-solomon-erasure-rattle/security/advisories/new).
Provide revisions, an artificial example, reproduction steps, the actual output and the expected one.
Never send real storage data or memory dumps.

Please report a wrong calculation, an incorrect contract, a proof gap, a successful build after a change
that should violate a contract, or a memory safety issue. For a problem specific to
[Rattle](https://github.com/anthropics/rattle/security), follow the upstream reporting process.

## Limits

Recovery assumes that the surviving rows belong to one correctly encoded stripe. The caller identifies
missing rows. Exactly `k` available rows cannot establish whether the original data were corrupted.
Validate the shard count, row widths and memory budget before allocating a stripe. The decoder
allocates the entire output. Field lookups depend on the data and carry no timing guarantee. The
verification covers no storage devices, persistence, backup procedure or integrity mechanism.
See [SOUNDNESS.md](SOUNDNESS.md).
