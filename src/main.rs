use eco_logistics_workload_scheduler::{Shipment, Vehicle, schedule};

fn main() {
    let shipments = [
        Shipment {
            id: "medical-supplies".into(),
            route: "north".into(),
            required_capacity: 8,
            priority: 10,
            active: true,
        },
        Shipment {
            id: "retail-stock".into(),
            route: "south".into(),
            required_capacity: 5,
            priority: 4,
            active: true,
        },
    ];
    let vehicles = [
        Vehicle {
            id: "truck-north".into(),
            capacity: 10,
            supported_routes: vec!["north".into()],
            active: true,
        },
        Vehicle {
            id: "truck-south".into(),
            capacity: 8,
            supported_routes: vec!["south".into()],
            active: true,
        },
    ];
    match schedule(&shipments, &vehicles) {
        Ok(result) => println!("Shipment schedule: {result:?}"),
        Err(error) => {
            eprintln!("scheduling failed: {error:?}");
            std::process::exit(1);
        }
    }
}
