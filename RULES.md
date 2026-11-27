# DCN Rust type rules

These rules apply to every crate in this workspace. `scripts/check-type-rules.sh`
enforces the mechanically checkable ones and runs in CI.

## R1 - one nominal type per construct

Every programming construct that needs to exist gets its own `struct` or `enum`,
declared in the crate that owns it. Two constructs never share one type, even when
their shapes match. A type may *contain* another type (composition); it may not
stand in for it.

## R2 - zero type aliases

`type X = Y;` is forbidden everywhere, including `pub type` and including
ergonomic shorthands. Signatures spell everything out:

```rust
fn load(&self) -> std::result::Result<Configuration, ConfigurationError>
```

not

```rust
type Result<T> = std::result::Result<T, ConfigurationError>;
```

## R3 - zero `#[derive]`

No type in this workspace carries a `#[derive(...)]` attribute. Every trait impl is
written by hand, in full. External crates may derive internally; we only call them.

## R4 - no anonymous or inline types

No `struct { .. }` used as a field type, no ad-hoc tuple structs standing in for a
named concept, no anonymous return types.

## R5 - no bare primitives or floats where a domain meaning exists

* `bool is_alive` becomes `NodeLiveness { Alive, MarkedDead }`
* `bool success` becomes `ResponseOutcome { Succeeded, Failed }`
* `f64` measures become integer measures (`RamKilobytes`, `UtilizationBasisPoints`,
  `ContributionBasisPoints`, ...).
* Floats exist only at the wire/JSON boundary, computed from integers with the same
  arithmetic the Zig implementation used, so the emitted bytes stay identical.

## R6 - `Option<T>` becomes a purpose-built enum where `None` has domain meaning

```rust
enum AssignmentState { Unassigned, AssignedTo(NodeId) }
enum ExecutionWindow { NotStarted, RunningSince(TimestampMillis), FinishedAt(TimestampMillis) }
enum TargetSelection { AnyNode, OnlyNodes(NodeIdList) }
```

`Option` is still correct for "the operation did not produce a value".

## R7 - full boilerplate block per type

Every declared type gets hand-written `Debug`, `Clone`, `PartialEq`, `Eq`, `Hash`
and `Default` (`Copy` too, where the type is `Copy`-able). Types that are ordered
also get `PartialOrd`/`Ord`. Nothing is left to a macro.
