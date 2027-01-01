# agent-passport-system

Verification-first Rust implementation of Agent Passport System (APS) artifact
verifiers.

This crate verifies existing APS artifacts. It creates none: no key generation,
no signing, no issuance, no revocation store.

```toml
[dependencies]
agent-passport-system = "0.3"
```

```rust
use agent_passport::delegation::{verify_chain_structure, verify_chain_authorization};
```

The package is `agent-passport-system`, matching the npm and PyPI packages. The
library is `agent_passport`.

## Scope

APS is specified in the Internet-Draft
[`draft-pidlisnyi-aps`](https://datatracker.ietf.org/doc/draft-pidlisnyi-aps/),
an individual submission. Its delegation record, `AuthorityDelegationV1`,
carries an `authority` object with seven required facets.

**This crate does not implement that record**, its revocation record, or the
`aps-mcp-1` authorization. For the delegation and revocation records, use the
TypeScript or Python SDK. For `aps-mcp-1`, use the TypeScript SDK.

This crate verifies `ReceiptV1` records, the older passport format and the older
delegation format.

## What it verifies

- **Canonicalization.** Two profiles, because routing an artifact through the
  wrong one produces a different preimage and a failed signature check. Legacy
  canonical sorts object keys and removes null-valued members; passports and
  legacy delegations sign over this form. Strict JCS is RFC 8785 and preserves
  null members; `action_ref` and receipt-core artifacts use it. The two differ
  exactly on null-valued object members, and a regression test pins the
  difference.
- **Ed25519 signatures** over raw hex keys and signatures, with strict
  verification.
- **Passports**, over the legacy canonical profile.
- **Delegations**, single-artifact and root-to-leaf chain.
- **ReceiptV1** structural validation with domain-separated preimages.
- **`action_ref`** scope canonicalization and computation.

## What it does not do, and what a pass does not prove

Read this section before relying on a result.

[The verification boundary](https://github.com/aeoess/agent-passport-rust/blob/main/docs/verification-boundary.md) draws the authority-against-integrity line, names the surface this release classified, and records that the rest were not classified.

**A structural pass is not an authorization.** `verify_chain_structure` returns
the unit type. `verify_chain_authorization` returns a `ChainAuthorization`
value. They are deliberately different types so a structural result cannot be
mistaken for an authorization result at a call site.

**Chain narrowing is checked against the effective ceiling carried from the
root.** Spend limit, spend unit, depth ceiling and activation floor are folded
into a bound as the chain is walked: the minimum spendLimit over the bounded
ancestors, the unit from the nearest bounded ancestor, the minimum maxDepth,
and the maximum notBefore. A link that omits one of those fields inherits the
ancestor bound rather than disabling the comparison, so a descendant cannot hold
a ceiling an ancestor bounded. Scope containment and expiry containment reject
an omitting child outright, which is transitively the same result. The ceiling
is derived only from the artifacts; it is never a remaining balance.

**Signatures establish static limits and not consumed state.** Nothing here
knows how much of a budget has been spent. A verified chain says what the
signed ceilings are. It does not say what capacity remains.

**Weak keys are refused.** Verification uses `verify_strict`, so a public key or
an `R` value that decodes to a small-order point is rejected. Such a key admits
a signature that does not depend on the message. Committed tests pin this.

**An unreadable timestamp fails closed.** A present but non-parsing `expiresAt`
or `notBefore` on a passport is an error of its own, `InvalidExpiry` or
`InvalidNotBefore`, not a skipped check: a limit the verifier cannot read is not
a limit it can honour, and skipping the comparison made writing garbage into the
field better for the holder than writing an honest date. The unreadable case is
reported separately from `Expired` and `NotYetValid`, which claim a limit was
read and found to have passed. Absence still leaves that edge of the window
open. The reference draws the same line.

**No verifier reads the wall clock.** Time-aware verification takes an explicit
evaluation time. No verifier trusts a self-minted root; authorization takes
explicit trust inputs, and verification without them reports a structural-only
status. Error messages never contain signed payload contents, keys, or
signatures.

## Conformance basis

Byte contracts are pinned to the TypeScript reference and to frozen conformance
vectors vendored under `tests/vectors`, including the adversarial
canonical-bytes set, ECMAScript number boundaries, lone-surrogate cases, and
`action_ref` parity fixtures. Where the Go and TypeScript references disagreed,
the port stopped on a named failing test rather than picking silently.

This is a fourth implementation by the same maintainer as the others. It is not
an independent implementation and does not establish independent verification of
the protocol.

## Status

0.3.2. Verification only. The crate forbids unsafe code and denies missing
documentation.

## Related implementations

- **TypeScript SDK**: https://www.npmjs.com/package/agent-passport-system ([repo](https://github.com/agent-passport-system/agent-passport-system))
- **Python SDK**: https://pypi.org/project/agent-passport-system/ ([repo](https://github.com/agent-passport-system/agent-passport-python))
- **Go SDK**: https://pkg.go.dev/github.com/aeoess/agent-passport-go ([repo](https://github.com/agent-passport-system/agent-passport-go))
- **MCP Server**: https://www.npmjs.com/package/agent-passport-system-mcp ([repo](https://github.com/agent-passport-system/agent-passport-mcp))

## License

Apache-2.0. Copyright Tymofii Pidlisnyi (Agent Passport System).
