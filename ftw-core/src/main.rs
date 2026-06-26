mod parser;
mod binning;
mod math_engine;
mod tuner;
mod state;

use std::io;
use tokio::net::UdpSocket;
use state::{TuneState, TuneBounds, TuningPhase, TuningDiscipline};
use tuner::{evaluate_camber, evaluate_suspension, evaluate_gearing, evaluate_differential, evaluate_arbs, evaluate_damping, evaluate_brakes};

#[tokio::main]
async fn main() -> io::Result<()> {
    let addr = "127.0.0.1:5607";
    let socket = match UdpSocket::bind(addr).await {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to bind to {}: {}", addr, e);
            return Err(e);
        }
    };

    println!("FTW Core listening for Forza telemetry on UDP {}", addr);

    // Initialize state and bounds
    let mut current_tune = TuneState {
        camber_front: -1.0,
        camber_rear: -1.0,
        final_drive: 3.50,
        diff_accel: 50.0,
        diff_decel: 50.0,
        bump_front: 8.0,
        rebound_front: 10.0,
        arb_front: 30.0,
        arb_rear: 30.0,
        consecutive_redline_sectors: 0,
        current_phase: TuningPhase::Clearance,
        discipline: TuningDiscipline::TimeAttack,
    };
    
    let bounds = TuneBounds {
        camber_min: -5.0,
        camber_max: 5.0,
    };

    // Task 2: Initialize a mutable TrackMap outside the main UDP listening loop.
    let mut track_map = binning::TrackMap::new();
    let mut packet_count = 0;

    // The buffer must be exactly 324 bytes
    let mut buf = [0u8; 324];

    loop {
        // Continuous loop that reads incoming packets
        match socket.recv_from(&mut buf).await {
            Ok((size, peer)) => {
                // If a received packet is not exactly 324 bytes, log a warning and drop it.
                if size != 324 {
                    eprintln!("Warning: Received packet of invalid size {} bytes from {}, dropping.", size, peer);
                    continue;
                }
                
                // Parse the packet
                match parser::parse_packet(&buf) {
                    Ok(data) => {
                        // Task 3: Pass it into binning::process_packet
                        binning::process_packet(&mut track_map, &data);
                        packet_count += 1;

                        // Task 4: Every 600 packets (approx 10 seconds)
                        if packet_count % 600 == 0 {
                            // Pick the current sector the car is in
                            if let Some(ref current_sector_id) = track_map.current_sector_id {
                                if let Some(sector) = track_map.sectors.get(current_sector_id) {
                                    if let Some(avgs) = math_engine::calculate_sector_averages(sector) {
                                        // Task 5: Formatted, readable output of filtered averages
                                        println!("\n====== 10 SECOND TELEMETRY UPDATE ======");
                                        println!("Current Track Sector : {}", current_sector_id);
                                    println!("Average Sector Speed : {:.1} km/h", avgs.speed * 3.6);
                                    println!("--- Filtered Tire Temperatures ---");
                                    println!("  Front Left : {:.1}°  |  Front Right : {:.1}°", avgs.tire_temp_fl, avgs.tire_temp_fr);
                                    println!("  Rear Left  : {:.1}°  |  Rear Right  : {:.1}°", avgs.tire_temp_rl, avgs.tire_temp_rr);
                                    println!("--- Filtered Suspension Travel ---");
                                    println!("  Front Left : {:.3}  |  Front Right : {:.3}", avgs.norm_suspension_travel_fl, avgs.norm_suspension_travel_fr);
                                    println!("  Rear Left  : {:.3}  |  Rear Right : {:.3}", avgs.norm_suspension_travel_rl, avgs.norm_suspension_travel_rr);
                                    
                                    // Routing logic based on Discipline
                                    if current_tune.discipline == TuningDiscipline::TimeAttack {
                                        if let Some(recommendation) = evaluate_suspension(&avgs, &mut current_tune, &bounds) {
                                            println!(">> TUNING RECOMMENDATION: {}", recommendation);
                                        }
                                        if let Some(recommendation) = evaluate_gearing(&avgs, &mut current_tune) {
                                            println!(">> TUNING RECOMMENDATION: {}", recommendation);
                                        }
                                        if let Some(recommendation) = evaluate_camber(&avgs, &mut current_tune, &bounds) {
                                            println!(">> TUNING RECOMMENDATION: {}", recommendation);
                                        }
                                        if let Some(recommendation) = evaluate_differential(&avgs, &mut current_tune) {
                                            println!(">> TUNING RECOMMENDATION: {}", recommendation);
                                        }
                                        if let Some(recommendation) = evaluate_arbs(&avgs, &mut current_tune) {
                                            println!(">> TUNING RECOMMENDATION: {}", recommendation);
                                        }
                                        if let Some(recommendation) = evaluate_damping(&avgs, &mut current_tune) {
                                            println!(">> TUNING RECOMMENDATION: {}", recommendation);
                                        }
                                        if let Some(recommendation) = evaluate_brakes(&avgs, &mut current_tune) {
                                            println!(">> TUNING RECOMMENDATION: {}", recommendation);
                                        }
                                    }
                                    
                                    println!("========================================\n");
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to parse telemetry: {}", e);
                    }
                }
            }
            Err(e) => {
                // Ensure error handling is robust
                eprintln!("Error receiving UDP packet: {}", e);
            }
        }
    }
}
