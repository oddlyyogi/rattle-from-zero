# ledger
A tiny bank ledger that Rattle proves never loses money.

## Promises
1. A transfer never changes the total money in the bank.
2. Every account id we touch exists in the ledger.
3. No balance ever goes below zero.
4. Arithmetic never overflows.
5. Every loop over the accounts finishes.
6. Money cannot be copied or silently dropped.
