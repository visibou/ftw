#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use std::sync::Arc;
use tokio::sync::Mutex;
use tauri::{Manager, State};
use std::io;
use tokio::net::UdpSocket;
use serde::Serialize;

use ftw_core::state::{TuneState, TuningPhase, TuningDiscipline, TuneBounds};
use ftw_core::math_engine::{SectorAverages, CornerPhase};
use ftw_core::parser;
use ftw_core::binning::Sector;
use ftw_core::tuner::{
    evaluate_camber, evaluate_suspension, evaluate_gearing, evaluate_differential,
    evaluate_arbs, evaluate_damping, evaluate_brakes,
};

#[derive(Clone, Serialize)]
struct TelemetryPayload {
    sector: String,
    averages: SectorAverages,
    active_phase: TuningPhase,
    recommendations: Vec<String>,
}

#[tauri::command]
async fn update_tune_state(state: State<'_, Arc<Mutex<TuneState>>>, new_state: TuneState) -> Result<(), ()> {
    let mut current = state.lock().await;
    *current = new_state;
    Ok(())
}

async fn start_udp_listener(window: tauri::Window, shared_state: Arc<Mutex<TuneState>>) -> io::Result<()> {
    let socket = UdpSocket::bind("0.0.0.0:10001").await?;
    let mut buf = [0; 1024];

    let mut current_sector_id = String::new();
    let mut current_sector = Sector::new(0);
    
    let bounds = TuneBounds {
        camber_min: -5.0,
        camber_max: 5.0,
    };

    loop {
        let (len, _addr) = socket.recv_from(&mut buf).await?;
        if let Ok(telemetry) = parser::parse_packet(&buf[..len]) {
            if telemetry.is_race_on == 1 {
                let x_grid = (telemetry.position_x / 20.0).round() as i32;
                let z_grid = (telemetry.position_z / 20.0).round() as i32;
                let grid_id = format!("X{}_Z{}", x_grid, z_grid);

                if grid_id != current_sector_id {
                    if !current_sector.telemetry.is_empty() {
                        if let Some(avgs) = ftw_core::math_engine::calculate_sector_averages(&current_sector) {
                            
                            let mut recommendations = Vec::new();
                            let mut current_tune = shared_state.lock().await;

                            // Run evaluations sequentially
                            if current_tune.discipline == TuningDiscipline::TimeAttack {
                                if let Some(rec) = evaluate_suspension(&avgs, &mut current_tune, &bounds) {
                                    recommendations.push(rec);
                                }
                                if let Some(rec) = evaluate_gearing(&avgs, &mut current_tune) {
                                    recommendations.push(rec);
                                }
                                if let Some(rec) = evaluate_camber(&avgs, &mut current_tune, &bounds) {
                                    recommendations.push(rec);
                                }
                                if let Some(rec) = evaluate_differential(&avgs, &mut current_tune) {
                                    recommendations.push(rec);
                                }
                                if let Some(rec) = evaluate_arbs(&avgs, &mut current_tune) {
                                    recommendations.push(rec);
                                }
                                if let Some(rec) = evaluate_damping(&avgs, &mut current_tune) {
                                    recommendations.push(rec);
                                }
                                if let Some(rec) = evaluate_brakes(&avgs, &mut current_tune) {
                                    recommendations.push(rec);
                                }
                            }

                            // Emit telemetry to React frontend
                            let payload = TelemetryPayload {
                                sector: current_sector_id.clone(),
                                averages: avgs,
                                active_phase: current_tune.current_phase,
                                recommendations,
                            };
                            let _ = window.emit("telemetry_update", payload);
                        }
                    }

                    current_sector_id = grid_id.clone();
                    current_sector = Sector::new(0);
                }
                current_sector.add_telemetry(telemetry);
            }
        }
    }
}

fn main() {
    let initial_tune_state = TuneState {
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

    let tune_state = Arc::new(Mutex::new(initial_tune_state));
    let tune_state_clone = tune_state.clone();

    tauri::Builder::default()
        .manage(tune_state)
        .invoke_handler(tauri::generate_handler![update_tune_state])
        .setup(move |app| {
            let window = app.get_window("main").unwrap();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = start_udp_listener(window, tune_state_clone).await {
                    eprintln!("UDP Listener error: {}", e);
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
