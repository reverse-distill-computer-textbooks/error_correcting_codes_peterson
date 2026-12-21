# Widened arithmetic-code lab

## Encode, add, and check

Two unsigned six-bit operands are encoded as three times their value. Addition in the widened datapath produces three times the true sum, at most 378, on a nine-bit bus. The checker accepts output words in the permitted range divisible by three. Check its decisions against explicit codeword membership over all 512 bus words.

If one result bit flips, the encoded value changes by a signed power of two, which is never divisible by three. This proves detection in that specific fault model. The checker does not repair the result or establish that an accepted word equals the intended sum; some pairs of flips can land on a different legal codeword.

- [Python model](examples/arithmetic.py)
- [Rust model](examples/arithmetic.rs)

```sh
python3 examples/arithmetic.py
rustc --edition=2021 -D warnings -O examples/arithmetic.rs -o /tmp/pet-an
/tmp/pet-an
```

## What the test counts

Across the 4,096 ordered operand pairs: 36,864 one-bit flips, all detected; 147,456 two-bit flips, 60,899 accepted despite a wrong value. Counts weight operand pairs equally; they are not unique codewords or observed field failure rates. The model assumes the operands, encoding, checker and output width are correct apart from the injected fault on the result bus.
