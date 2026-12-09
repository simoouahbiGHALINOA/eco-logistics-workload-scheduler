use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shipment {
    pub id: String,
    pub route: String,
    pub required_capacity: u32,
    pub priority: u32,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vehicle {
    pub id: String,
    pub capacity: u32,
    pub supported_routes: Vec<String>,
    pub active: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Assignment {
    pub shipment_id: String,
    pub vehicle_id: String,
    pub unused_capacity: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Schedule {
    pub assignments: Vec<Assignment>,
    pub deferred_shipments: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ScheduleError {
    EmptyShipmentId,
    EmptyVehicleId,
    EmptyRoute,
    InvalidShipmentCapacity,
    InvalidVehicleCapacity,
    NoSupportedRoutes,
    DuplicateShipmentId,
    DuplicateVehicleId,
    DuplicateVehicleRoute,
}

/// Assigns active shipments by descending priority, then shipment ID.
///
/// Each vehicle is used at most once. Compatible vehicles are selected by
/// best fit (least unused capacity), with vehicle ID as the final tie-breaker.
pub fn schedule(shipments: &[Shipment], vehicles: &[Vehicle]) -> Result<Schedule, ScheduleError> {
    let mut shipment_ids = BTreeSet::new();
    for shipment in shipments {
        if shipment.id.trim().is_empty() {
            return Err(ScheduleError::EmptyShipmentId);
        }
        if shipment.route.trim().is_empty() {
            return Err(ScheduleError::EmptyRoute);
        }
        if shipment.required_capacity == 0 {
            return Err(ScheduleError::InvalidShipmentCapacity);
        }
        if !shipment_ids.insert(shipment.id.as_str()) {
            return Err(ScheduleError::DuplicateShipmentId);
        }
    }

    let mut vehicle_ids = BTreeSet::new();
    for vehicle in vehicles {
        if vehicle.id.trim().is_empty() {
            return Err(ScheduleError::EmptyVehicleId);
        }
        if vehicle.capacity == 0 {
            return Err(ScheduleError::InvalidVehicleCapacity);
        }
        if vehicle.supported_routes.is_empty() {
            return Err(ScheduleError::NoSupportedRoutes);
        }
        if !vehicle_ids.insert(vehicle.id.as_str()) {
            return Err(ScheduleError::DuplicateVehicleId);
        }
        let mut routes = BTreeSet::new();
        for route in &vehicle.supported_routes {
            if route.trim().is_empty() {
                return Err(ScheduleError::EmptyRoute);
            }
            if !routes.insert(route.as_str()) {
                return Err(ScheduleError::DuplicateVehicleRoute);
            }
        }
    }

    let mut eligible = shipments
        .iter()
        .filter(|shipment| shipment.active)
        .collect::<Vec<_>>();
    eligible.sort_by(|left, right| {
        right
            .priority
            .cmp(&left.priority)
            .then_with(|| left.id.cmp(&right.id))
    });

    let mut used_vehicles = BTreeSet::new();
    let mut result = Schedule {
        assignments: Vec::new(),
        deferred_shipments: Vec::new(),
    };

    for shipment in eligible {
        let best_vehicle = vehicles
            .iter()
            .filter(|vehicle| {
                vehicle.active
                    && !used_vehicles.contains(vehicle.id.as_str())
                    && vehicle.capacity >= shipment.required_capacity
                    && vehicle
                        .supported_routes
                        .iter()
                        .any(|route| route == &shipment.route)
            })
            .min_by(|left, right| {
                (left.capacity - shipment.required_capacity, &left.id)
                    .cmp(&(right.capacity - shipment.required_capacity, &right.id))
            });

        if let Some(vehicle) = best_vehicle {
            used_vehicles.insert(vehicle.id.as_str());
            result.assignments.push(Assignment {
                shipment_id: shipment.id.clone(),
                vehicle_id: vehicle.id.clone(),
                unused_capacity: vehicle.capacity - shipment.required_capacity,
            });
        } else {
            result.deferred_shipments.push(shipment.id.clone());
        }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::{Assignment, Schedule, ScheduleError, Shipment, Vehicle, schedule};

    fn shipment(id: &str, route: &str, capacity: u32, priority: u32) -> Shipment {
        Shipment {
            id: id.into(),
            route: route.into(),
            required_capacity: capacity,
            priority,
            active: true,
        }
    }

    fn vehicle(id: &str, capacity: u32, routes: &[&str]) -> Vehicle {
        Vehicle {
            id: id.into(),
            capacity,
            supported_routes: routes.iter().map(|route| (*route).into()).collect(),
            active: true,
        }
    }

    #[test]
    fn respects_route_capacity_and_best_fit_constraints() {
        let result = schedule(
            &[
                shipment("north-load", "north", 8, 10),
                shipment("south-load", "south", 6, 9),
                shipment("oversized", "north", 13, 8),
            ],
            &[
                vehicle("north-large", 12, &["north"]),
                vehicle("north-exact", 8, &["north"]),
                vehicle("south-only", 6, &["south"]),
                vehicle("wrong-route", 100, &["east"]),
            ],
        )
        .expect("valid schedule");

        assert_eq!(
            result,
            Schedule {
                assignments: vec![
                    Assignment {
                        shipment_id: "north-load".into(),
                        vehicle_id: "north-exact".into(),
                        unused_capacity: 0,
                    },
                    Assignment {
                        shipment_id: "south-load".into(),
                        vehicle_id: "south-only".into(),
                        unused_capacity: 0,
                    },
                ],
                deferred_shipments: vec!["oversized".into()],
            }
        );
    }

    #[test]
    fn is_independent_of_input_order_and_uses_stable_tie_breakers() {
        let shipments = [
            shipment("beta", "north", 5, 4),
            shipment("alpha", "north", 5, 4),
        ];
        let vehicles = [
            vehicle("truck-b", 7, &["north"]),
            vehicle("truck-a", 7, &["north"]),
        ];
        let forward = schedule(&shipments, &vehicles).expect("valid schedule");
        let reverse = schedule(
            &[shipments[1].clone(), shipments[0].clone()],
            &[vehicles[1].clone(), vehicles[0].clone()],
        )
        .expect("valid schedule");

        assert_eq!(forward, reverse);
        assert_eq!(forward.assignments[0].shipment_id, "alpha");
        assert_eq!(forward.assignments[0].vehicle_id, "truck-a");
        assert_eq!(forward.assignments[1].shipment_id, "beta");
        assert_eq!(forward.assignments[1].vehicle_id, "truck-b");
    }

    #[test]
    fn higher_priority_shipment_gets_the_only_compatible_vehicle() {
        let result = schedule(
            &[
                shipment("later", "north", 2, 1),
                shipment("urgent", "north", 2, 9),
            ],
            &[vehicle("truck", 2, &["north"])],
        )
        .expect("valid schedule");

        assert_eq!(result.assignments[0].shipment_id, "urgent",);
        assert_eq!(result.deferred_shipments, vec!["later"]);
    }

    #[test]
    fn inactive_shipments_and_vehicles_are_not_scheduled() {
        let mut inactive_shipment = shipment("paused", "north", 1, 100);
        inactive_shipment.active = false;
        let mut inactive_vehicle = vehicle("offline", 10, &["north"]);
        inactive_vehicle.active = false;

        let result = schedule(
            &[inactive_shipment, shipment("ready", "north", 1, 1)],
            &[inactive_vehicle],
        )
        .expect("valid schedule");

        assert!(result.assignments.is_empty());
        assert_eq!(result.deferred_shipments, vec!["ready"]);
    }

    #[test]
    fn rejects_invalid_and_ambiguous_inputs() {
        assert_eq!(
            schedule(&[shipment("  ", "north", 1, 0)], &[]),
            Err(ScheduleError::EmptyShipmentId)
        );
        assert_eq!(
            schedule(&[shipment("s1", " ", 1, 0)], &[]),
            Err(ScheduleError::EmptyRoute)
        );
        assert_eq!(
            schedule(&[shipment("s1", "north", 0, 0)], &[]),
            Err(ScheduleError::InvalidShipmentCapacity)
        );
        assert_eq!(
            schedule(
                &[shipment("s1", "north", 1, 0), shipment("s1", "south", 1, 0)],
                &[]
            ),
            Err(ScheduleError::DuplicateShipmentId)
        );
        assert_eq!(
            schedule(&[], &[vehicle("v1", 0, &["north"])]),
            Err(ScheduleError::InvalidVehicleCapacity)
        );
        assert_eq!(
            schedule(&[], &[vehicle("v1", 1, &[])]),
            Err(ScheduleError::NoSupportedRoutes)
        );
        assert_eq!(
            schedule(&[], &[vehicle("v1", 1, &["north", "north"])]),
            Err(ScheduleError::DuplicateVehicleRoute)
        );
        assert_eq!(
            schedule(
                &[],
                &[vehicle("v1", 1, &["north"]), vehicle("v1", 2, &["south"])]
            ),
            Err(ScheduleError::DuplicateVehicleId)
        );
    }
}
