# Y2Reborn working rules

Write code to [the coding standard](https://github.com/SchulzCode/Y2Linux/blob/main/docs/CODING-STANDARD.md)
(Y2Linux `docs/CODING-STANDARD.md`; it covers Reborn and the platform alike). Before a commit, Y2Linux's
`tools/development/platform-gate.sh` must print `GATE OK`: it formats Reborn, runs clippy and all its tests, the contract
test and the code-quality ratchet.

Records from the platform are read in their `y2p-contract` types; the contract crate is edited in Y2Linux only and
copied here with `release.py sync-contract`.

Preserve the existing configured Git author/committer identity. Do not modify identity settings or add model
attribution.
