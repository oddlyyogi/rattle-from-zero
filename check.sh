#!/bin/bash
# check.sh: repository checks that run in CI without a Rattle compiler (bootstrapping one takes hours).
# The proofs themselves are checked by `bazel build` on an x86-64 Linux machine with Rattle built (see README).
set -euo pipefail
fail=0
for d in chapters/*/; do
  [ -f "$d/README.md" ] || { echo "missing README.md in $d"; fail=1; }
done
# never pass a build by switching proofs off
if grep -rIn --include='BUILD.bazel' -E 'proved *= *False' . ; then echo "proved = False found"; fail=1; fi
if grep -rIn --include='*.sh' --include='*.md' -E 'rattle build --unproved' . | grep -v 'never' ; then echo "unproved build found"; fail=1; fi
# no secrets or machine details
if grep -rIn -E '(^|[^0-9.])((1[0-9]{2}|2[0-4][0-9]|25[0-5]|[1-9][0-9]?)\.){3}[0-9]{1,3}([^0-9.]|$)' --exclude-dir=.git . | grep -v -E '(127\.0\.0\.1|203\.0\.113\.|198\.51\.100\.|192\.0\.2\.|[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+-)' ; then echo "IP address found"; fail=1; fi
if grep -rIn -E 'AKIA[0-9A-Z]{16}|BEGIN (RSA|OPENSSH) PRIVATE KEY' --exclude-dir=.git . ; then echo "secret found"; fail=1; fi
[ $fail = 0 ] && echo "repository checks passed" || exit 1
