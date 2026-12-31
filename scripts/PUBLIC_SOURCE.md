# Public source protection

- Pull requests run Windows Rust tests and JavaScript syntax checks, a source-only guard and CodeQL. Dependency updates create separate PRs.
- Install the local pre-push guard before publishing; a check after push cannot undo public disclosure. The guard checks every introduced commit and reports only file, line and rule.
- Do not bypass a blocked check: inspect the source locally, remove real data or replace it with a synthetic fixture/configuration, and check the entire history being pushed. Rotate any credential that was exposed.
- Heuristic checks cannot identify every confidential value. Human review remains necessary for ambiguous results and corporate data. Do not assume an automatic redaction is correct.
- Only reviewed source goes into PRs. Keep real Excel/PDF, local DB, access records, secret values and private acceptance fixtures outside the published repository.
