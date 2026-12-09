# Architecture

## Purpose

The library creates a deterministic, capacity- and route-constrained plan from shipment and vehicle input slices. It has no database, clock, network, or mutable global state.

## Scheduling flow

1. Validate all shipment IDs, routes, positive capacity requirements, and unique IDs.
2. Validate vehicle IDs, positive capacity, non-empty supported routes, and unique IDs/routes.
3. Sort active shipments by descending priority, then ascending ID.
4. For each shipment, choose the unused active vehicle that supports its exact route and has sufficient capacity. Select the least-waste fit, then the lexicographically smallest vehicle ID.
5. Return assignments in scheduling order and active unassigned shipments in the same deterministic order.

Vehicle capacity is a per-assignment limit; each vehicle can carry only one shipment in a plan. Exact route matching is case-sensitive. The greedy policy preserves priority but does not promise a globally maximal number of assignments.

## Interfaces and operations

- `schedule(&[Shipment], &[Vehicle]) -> Result<Schedule, ScheduleError>` validates input and produces the plan.
- `src/main.rs` runs a small north/south route example.
- Unit tests cover route and capacity filtering, best fit, stable tie-breaking, deferred and inactive records, and invalid input.
- GitHub Actions validates formatting, Clippy warnings, tests, and build. The Pages workflow deploys only the static `docs/` site when run on the default branch.
