# rattle-mini-bank

I vibe-coded the same tiny bank transfer function in Python, Rust, and Anthropic's [Rattle](https://github.com/anthropics/rattle).
Python and Rust shipped with bugs that passed their tests. Rattle refused to compile until the bugs were gone, which took 5 tries.

## The spec

Write `transfer(bank, from, to, amount)` that moves money between two accounts (Alice and Bob).
It must never create money out of thin air: the total balance after a transfer must equal the total before.

In Rattle that rule is written as a contract the compiler has to prove:

```
ensures { result.alice + result.bob ≡ bank.alice + bank.bob }
```

## Python

```
python3 python/bank.py
```

Output:

```
Python normal test PASSED: {'alice': 60, 'bob': 140} total = 200
Python EXPLOIT (Alice sends -$1,000,000 to Bob): {'alice': 1000100, 'bob': -999900} Alice now has $1,000,100
```

The test passes. A negative amount lets Alice take a million from Bob.

## Rust

Tests:

```
rustc --edition 2021 --test rust/bank.rs -o bank_test && ./bank_test
```

```
test tests::test_alice_pays_bob ... ok
test tests::test_insufficient_funds ... ok
test result: ok. 2 passed; 0 failed
```

Exploit:

```
rustc --edition 2021 rust/bank.rs -o bank_demo && ./bank_demo
```

```
Rust EXPLOIT (Alice transfers $100 to herself): alice=$200 bob=$100 total=$300 (was $200!)
```

`u64` blocks negative amounts, and both tests pass, but sending money to yourself doubles it.

## Rattle, 5 tries

Each `rattle/tryN/` has `src/main.rt` (code + contract) and `proofs/Lib.antt` (proof tactics).

| Try | Change | Result |
| --- | --- | --- |
| 1 | No balance check | Rejected: can withdraw more than you own (`from_bal - amount` underflows) |
| 2 | Added `if from_bal < amount { return bank; }` | Rejected: `to_bal + amount` can overflow u64 |
| 3 | Added `requires { bank.alice + bank.bob < 2^64 }` | Rejected: self-transfer (`from == to`) doubles your money |
| 4 | Added `if from_id == to_id { return bank; }` | Rejected: fake account IDs (e.g. 2 and 3) both map to Bob, so it is still a self-transfer |
| 5 | Return early if `from_id > 1 \|\| to_id > 1 \|\| from_id == to_id` | Verified: the compiler proved total balance is always conserved |

Try 4 is the interesting one: the self-transfer check looked like a fix, but any ID other than 0 is treated as Bob, so `transfer(bank, 2, 3, x)` still double counts.

## Rerunning the Rattle tries

1. Get Rattle. Building [anthropics/rattle](https://github.com/anthropics/rattle) from source takes around 4 to 6 hours. A prebuilt unofficial binary is at [oh-meh/rattle-unofficial-build](https://github.com/oh-meh/rattle-unofficial-build) (not made or endorsed by Anthropic).
2. Check the Rattle logic libraries once (`rattle logic ...`, see the Rattle repo) to get a `--checked-logic` dir and a `--logic-hashes` file.
3. Put those flags, plus one `--logic name=dir` per library, in a file, one argument per line.
4. Run:

```
RATTLE=/path/to/rattle LOGIC_ARGS_FILE=logic.args ./verify.sh rattle/try5
```

`verify.sh` runs Rattle's 4 stages (contracts, theorem, typing, verdict). Tries 1 to 4 fail with an unproven contract. Try 5 produces a verified x86-64 binary in `rattle/try5/out/`.

Rattle is a research preview and not security audited. This is a toy experiment, not banking code.
