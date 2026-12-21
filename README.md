# Error-Correcting Codes: Peterson and Weldon

Independent study notes on W. Wesley Peterson and E. J. Weldon Jr.'s **second edition** (MIT Press, 1972). The section-level contents of Peterson's solo 1961 original could not be verified, so this companion is explicitly aligned to the expanded second edition.

Open the [chapter index](CHAPTERS.md) or serve this directory with `python3 -m http.server 8000` and visit `http://localhost:8000` for the searchable reader. The notes and labs need no third-party packages; the reader loads its three rendering libraries from public CDNs.

## Read by fault model

A memory upset may flip a bit. A link may lose framing. A datapath may produce a damaged value. These faults produce different observations, so they need different checks and recovery rules.

- Read chapters 1–6 to connect channel assumptions to distance, syndromes and feasible redundancy.
- Read chapters 7–12 to connect representation and decoding to shift-register logic, burst faults and block alignment.
- Read chapters 13–15 to compare stateful trellis decoding with checking an arithmetic result. Run the [Python and Rust arithmetic-code lab](examples.md) before extrapolating its guarantees.

![Widened encoded addition flow](diagrams/encoded-adder.svg)

These notes cover accidental corruption, not authentication or cryptography. See [edition evidence and references](REFERENCES.md); all study prose, practice, lab code and diagrams are original.
