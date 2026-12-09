# eco-logistics-workload-scheduler

A deterministic shipment scheduler that assigns loads to route-compatible vehicles while respecting capacity and one-trip-per-vehicle constraints.

## Scheduling policy

- Inactive shipments and vehicles are excluded.
- Active shipments are considered by descending priority, then shipment ID.
- A vehicle is eligible only when it supports the shipment's exact, case-sensitive route and has enough capacity.
- The best-fit eligible vehicle is chosen (least unused capacity, then vehicle ID), and is used at most once.
- Active shipments without an eligible available vehicle are returned as deferred; inactive shipments are omitted.
- Identifiers and routes must not be blank, capacities must be positive, and duplicate shipment/vehicle IDs or duplicate routes on a vehicle are rejected.

This is a deterministic greedy scheduler, not a global optimizer: an early high-priority assignment may leave a later shipment deferred even if a different overall assignment could fit more shipments.

## Run

```powershell
cargo run
```

## Validate

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --all-targets
```

## Architecture and Pages

The safe Rust library contains the shipment/vehicle model, validation rules, deterministic assignment policy, and focused unit tests. `docs/architecture.md` describes the scheduling flow. `docs/index.html` is a static GitHub Pages overview; `docs/chat.html` is a lightweight project FAQ, not a connected AI service.
