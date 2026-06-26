use std::collections::HashMap;
use crate::parser::TelemetryData;

#[allow(dead_code)]
pub struct Sector {
    pub id: String,
    pub telemetry: Vec<TelemetryData>,
}

pub struct TrackMap {
    pub sectors: HashMap<String, Sector>,
    pub current_sector_id: Option<String>,
}

impl TrackMap {
    pub fn new() -> Self {
        Self {
            sectors: HashMap::new(),
            current_sector_id: None,
        }
    }
}

pub fn process_packet(track: &mut TrackMap, packet: &TelemetryData) {
    // Task 5: Calculate x_grid and z_grid by dividing by 20.0 and rounding
    let x_grid = (packet.position_x / 20.0).round() as i32;
    let z_grid = (packet.position_z / 20.0).round() as i32;
    
    // Task 4: A sector's ID should now be a String formatted as "X{x_grid}_Z{z_grid}"
    let sector_id = format!("X{}_Z{}", x_grid, z_grid);
    
    track.current_sector_id = Some(sector_id.clone());

    // Fetch or create the sector
    let sector = track.sectors.entry(sector_id.clone()).or_insert_with(|| Sector {
        id: sector_id,
        telemetry: Vec::new(),
    });

    sector.telemetry.push(*packet);
}
