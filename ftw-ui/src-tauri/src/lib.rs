use std::sync::Arc;
use tokio::sync::Mutex;
use tauri::{Manager, State, Emitter};
use std::io;
use std::fs;
use tokio::net::UdpSocket;
use serde::{Serialize, Deserialize};

use ftw_core::state::{TuneState, TuningPhase, TuningDiscipline, TuneBounds, CarMetadata, Drivetrain, UnlockedTuning};
use ftw_core::math_engine::SectorAverages;
use ftw_core::parser;
use ftw_core::binning::Sector;
use ftw_core::tuner::{diagnose_handling, evaluate_lap_time};

#[derive(Clone, Serialize)]
struct TelemetryPayload {
    sector: String,
    averages: SectorAverages,
    active_phase: TuningPhase,
    recommendations: Vec<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct GlobalTuneData {
    pub state: TuneState,
    pub bounds: TuneBounds,
    pub metadata: CarMetadata,
}

#[tauri::command]
async fn update_tune_state(
    state_manager: State<'_, Arc<Mutex<GlobalTuneData>>>, 
    new_state: TuneState, 
    new_bounds: TuneBounds,
    new_metadata: CarMetadata
) -> Result<(), ()> {
    let mut current = state_manager.lock().await;
    current.state = new_state;
    current.bounds = new_bounds;
    current.metadata = new_metadata;
    Ok(())
}

#[tauri::command]
fn save_profile(app: tauri::AppHandle, name: String, data: GlobalTuneData) -> Result<String, String> {
    let mut path = app.path().app_data_dir().map_err(|e| format!("Get AppData Failed: {}", e))?;
    path.push("profiles");
    fs::create_dir_all(&path).map_err(|e| format!("Create Dir Failed: {}", e))?;
    
    path.push(format!("{}.json", name));
    let json = serde_json::to_string_pretty(&data).map_err(|e| format!("Serialize Failed: {}", e))?;
    fs::write(&path, json).map_err(|e| format!("Write Failed: {}", e))?;
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
fn load_profile(app: tauri::AppHandle, name: String) -> Result<GlobalTuneData, String> {
    let mut path = app.path().app_data_dir().map_err(|e| format!("Get AppData Failed: {}", e))?;
    path.push("profiles");
    path.push(format!("{}.json", name));
    
    let json = fs::read_to_string(&path).map_err(|e| format!("Read Failed at {}: {}", path.display(), e))?;
    let data: GlobalTuneData = serde_json::from_str(&json).map_err(|e| format!("Parse Failed: {}", e))?;
    Ok(data)
}

#[tauri::command]
fn list_profiles(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let mut profiles = Vec::new();
    let mut path = app.path().app_data_dir().map_err(|e| format!("Get AppData Failed: {}", e))?;
    path.push("profiles");
    
    if !path.exists() {
        return Ok(profiles);
    }
    
    let entries = fs::read_dir(&path).map_err(|e| format!("Read Dir Failed at {}: {}", path.display(), e))?;
    for entry in entries.flatten() {
        if let Ok(file_type) = entry.file_type() {
            if file_type.is_file() {
                let file_name = entry.file_name().to_string_lossy().into_owned();
                if file_name.ends_with(".json") {
                    profiles.push(file_name.replace(".json", ""));
                }
            }
        }
    }
    Ok(profiles)
}

async fn start_udp_listener(window: tauri::WebviewWindow, shared_state: Arc<Mutex<GlobalTuneData>>) -> io::Result<()> {
    let socket = UdpSocket::bind("0.0.0.0:10001").await?;
    let mut buf = [0; 1024];

    let mut current_sector_id = String::new();
    let mut current_lap_number = 0;
    let mut previous_lap_time_running = 0.0;
    
    let mut current_sector = Sector {
        id: String::new(),
        telemetry: Vec::new(),
    };

    let mut packet_count = 0;

    loop {
        let (len, _addr) = socket.recv_from(&mut buf).await?;
        if let Ok(telemetry) = parser::parse_packet(&buf[..len]) {
            packet_count += 1;
            if packet_count % 5 == 0 {
                let _ = window.emit("telemetry_live", telemetry);
            }

            if telemetry.is_race_on == 1 {
                if telemetry.lap_number > current_lap_number {
                    let mut current_tune = shared_state.lock().await;
                    current_tune.state.last_lap_time = previous_lap_time_running;
                    current_lap_number = telemetry.lap_number;
                } else if telemetry.lap_number < current_lap_number {
                    current_lap_number = telemetry.lap_number;
                }
                previous_lap_time_running = telemetry.current_lap_time;

                let x_grid = (telemetry.position_x / 20.0).round() as i32;
                let z_grid = (telemetry.position_z / 20.0).round() as i32;
                let grid_id = format!("X{}_Z{}", x_grid, z_grid);

                if grid_id != current_sector_id {
                    if !current_sector.telemetry.is_empty() {
                        if let Some(avgs) = ftw_core::math_engine::calculate_sector_averages(&current_sector) {
                            
                            let mut recommendations = Vec::new();
                            let mut current_tune = shared_state.lock().await;
                            let tune_data = &mut *current_tune;
                            let state_ref = &mut tune_data.state;
                            let bounds_ref = &tune_data.bounds;
                            let metadata_ref = &tune_data.metadata;

                            if state_ref.discipline == TuningDiscipline::TimeAttack {
                                if let Some(rec) = diagnose_handling(&avgs, state_ref, bounds_ref, metadata_ref) {
                                    recommendations.push(rec);
                                }
                                if let Some(rec) = evaluate_lap_time(state_ref) {
                                    recommendations.push(rec);
                                }
                            }

                            let payload = TelemetryPayload {
                                sector: current_sector_id.clone(),
                                averages: avgs,
                                active_phase: state_ref.current_phase,
                                recommendations,
                            };
                            let _ = window.emit("telemetry_update", payload);
                        }
                    }

                    current_sector_id = grid_id.clone();
                    current_sector = Sector {
                        id: grid_id.clone(),
                        telemetry: Vec::new(),
                    };
                }
                current_sector.telemetry.push(telemetry);
            }
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_tune_state = TuneState {
        pressure_front: 30.0,
        pressure_rear: 30.0,
        gear_1: 2.89,
        gear_2: 1.99,
        gear_3: 1.49,
        gear_4: 1.16,
        gear_5: 0.94,
        gear_6: 0.78,
        gear_7: 0.65,
        gear_8: 0.55,
        gear_9: 0.45,
        gear_10: 0.35,
        final_drive: 3.50,
        camber_front: -1.0,
        camber_rear: -1.0,
        toe_front: 0.0,
        toe_rear: 0.0,
        caster: 5.0,
        arb_front: 30.0,
        arb_rear: 30.0,
        springs_front: 500.0,
        springs_rear: 500.0,
        ride_height_front: 5.0,
        ride_height_rear: 5.0,
        rebound_front: 10.0,
        rebound_rear: 10.0,
        bump_front: 8.0,
        bump_rear: 8.0,
        aero_front: 100.0,
        aero_rear: 100.0,
        brake_balance: 50.0,
        brake_pressure: 100.0,
        diff_accel_front: 50.0,
        diff_decel_front: 0.0,
        diff_accel_rear: 50.0,
        diff_decel_rear: 50.0,
        diff_center: 50.0,
        baseline_lap_time: 0.0,
        last_lap_time: 0.0,
        consecutive_redline_sectors: 0,
        current_phase: TuningPhase::Clearance,
        discipline: TuningDiscipline::TimeAttack,
    };

    let initial_tune_bounds = TuneBounds {
        pressure_front_min: 15.0, pressure_front_max: 55.0,
        pressure_rear_min: 15.0, pressure_rear_max: 55.0,
        gear_1_min: 0.48, gear_1_max: 6.00,
        gear_2_min: 0.48, gear_2_max: 6.00,
        gear_3_min: 0.48, gear_3_max: 6.00,
        gear_4_min: 0.48, gear_4_max: 6.00,
        gear_5_min: 0.48, gear_5_max: 6.00,
        gear_6_min: 0.48, gear_6_max: 6.00,
        gear_7_min: 0.48, gear_7_max: 6.00,
        gear_8_min: 0.48, gear_8_max: 6.00,
        gear_9_min: 0.48, gear_9_max: 6.00,
        gear_10_min: 0.48, gear_10_max: 6.00,
        final_drive_min: 2.20, final_drive_max: 6.10,
        camber_front_min: -5.0, camber_front_max: 5.0,
        camber_rear_min: -5.0, camber_rear_max: 5.0,
        toe_front_min: -5.0, toe_front_max: 5.0,
        toe_rear_min: -5.0, toe_rear_max: 5.0,
        caster_min: 1.0, caster_max: 7.0,
        arb_front_min: 1.0, arb_front_max: 65.0,
        arb_rear_min: 1.0, arb_rear_max: 65.0,
        springs_front_min: 100.0, springs_front_max: 1500.0,
        springs_rear_min: 100.0, springs_rear_max: 1500.0,
        ride_height_front_min: 3.0, ride_height_front_max: 8.0,
        ride_height_rear_min: 3.0, ride_height_rear_max: 8.0,
        rebound_front_min: 1.0, rebound_front_max: 20.0,
        rebound_rear_min: 1.0, rebound_rear_max: 20.0,
        bump_front_min: 1.0, bump_front_max: 20.0,
        bump_rear_min: 1.0, bump_rear_max: 20.0,
        aero_front_min: 0.0, aero_front_max: 1000.0,
        aero_rear_min: 0.0, aero_rear_max: 1000.0,
        brake_balance_min: 0.0, brake_balance_max: 100.0,
        brake_pressure_min: 0.0, brake_pressure_max: 200.0,
        diff_accel_front_min: 0.0, diff_accel_front_max: 100.0,
        diff_decel_front_min: 0.0, diff_decel_front_max: 100.0,
        diff_accel_rear_min: 0.0, diff_accel_rear_max: 100.0,
        diff_decel_rear_min: 0.0, diff_decel_rear_max: 100.0,
        diff_center_min: 0.0, diff_center_max: 100.0,
    };

    let initial_car_metadata = CarMetadata {
        drivetrain: Drivetrain::AWD,
        gear_count: 6,
        unlocked_tuning: UnlockedTuning {
            can_tune_tires: true,
            can_tune_gearing: true,
            can_tune_alignment: true,
            can_tune_arbs: true,
            can_tune_springs: true,
            can_tune_damping: true,
            can_tune_aero_front: true,
            can_tune_aero_rear: true,
            can_tune_brakes: true,
            can_tune_diff: true,
        },
    };

    let tune_data = Arc::new(Mutex::new(GlobalTuneData {
        state: initial_tune_state,
        bounds: initial_tune_bounds,
        metadata: initial_car_metadata,
    }));
    let tune_data_clone = tune_data.clone();

    tauri::Builder::default()
        .manage(tune_data)
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![update_tune_state, save_profile, load_profile, list_profiles])
        .setup(move |app| {
            let window = app.get_webview_window("main").unwrap();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = start_udp_listener(window, tune_data_clone).await {
                    eprintln!("UDP Listener error: {}", e);
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
