use crate::math_engine::{SectorAverages, CornerPhase};
use crate::state::{TuneState, TuneBounds, CarMetadata};

pub fn diagnose_handling(sector_data: &SectorAverages, state: &TuneState, bounds: &TuneBounds, metadata: &CarMetadata) -> Option<String> {
    // 5. Damping Target Matching Rule (Static Check)
    if metadata.unlocked_tuning.can_tune_damping {
        let target_bump_front = state.rebound_front * 0.40;
        if (state.bump_front - target_bump_front).abs() > 0.5 {
            return Some(format!("Improper Damping Ratio. Adjust Front Bump to {:.1}.", target_bump_front));
        }
        let target_bump_rear = state.rebound_rear * 0.40;
        if (state.bump_rear - target_bump_rear).abs() > 0.5 {
            return Some(format!("Improper Damping Ratio. Adjust Rear Bump to {:.1}.", target_bump_rear));
        }
    }

    let front_slip = (sector_data.tire_slip_ratio_fl + sector_data.tire_slip_ratio_fr) / 2.0;
    let rear_slip = (sector_data.tire_slip_ratio_rl + sector_data.tire_slip_ratio_rr) / 2.0;
    
    // Card B4: Suspension Travel Validation (Clearance Phase)
    if metadata.unlocked_tuning.can_tune_springs {
        let min_suspension = sector_data.norm_suspension_travel_fl
            .min(sector_data.norm_suspension_travel_fr)
            .min(sector_data.norm_suspension_travel_rl)
            .min(sector_data.norm_suspension_travel_rr);
        
        if min_suspension <= 0.02 {
            let target_height = (state.ride_height_front + 0.5).clamp(bounds.ride_height_front_min, bounds.ride_height_front_max);
            return Some(format!("Suspension Bottoming Out. Adjust Ride Height to {:.1}.", target_height));
        }
    }

    match sector_data.detected_phase {
        CornerPhase::Braking => {
            let front_suspension = (sector_data.norm_suspension_travel_fl + sector_data.norm_suspension_travel_fr) / 2.0;
            // Card B1: Entry Nose Dive
            if metadata.unlocked_tuning.can_tune_damping && front_suspension < 0.05 && sector_data.acceleration_z < -0.2 {
                let target = (state.bump_front + 0.5).clamp(bounds.bump_front_min, bounds.bump_front_max);
                return Some(format!("Nose Dive Under Braking. Adjust Front Bump Damping to {:.1}.", target));
            }
            // Brake Bias Lockup Protocol
            if metadata.unlocked_tuning.can_tune_brakes {
                let front_rot = (sector_data.wheel_rotation_speed_fl + sector_data.wheel_rotation_speed_fr) / 2.0;
                let rear_rot = (sector_data.wheel_rotation_speed_rl + sector_data.wheel_rotation_speed_rr) / 2.0;
                
                if front_rot <= 0.1 && rear_rot > 1.0 {
                    let target = (state.brake_balance - 1.0).clamp(bounds.brake_balance_min, bounds.brake_balance_max);
                    return Some(format!("Front Lockup Detected. Shift Brake Bias to {:.1}% (Rearward).", target));
                }
                if rear_rot <= 0.1 && front_rot > 1.0 {
                    let target = (state.brake_balance + 1.0).clamp(bounds.brake_balance_min, bounds.brake_balance_max);
                    return Some(format!("Rear Lockup Detected. Shift Brake Bias to {:.1}% (Forward).", target));
                }
            }
        },
        CornerPhase::TurnIn => {
            // Card U1 & O1: Entry Balance Protocol
            if front_slip > rear_slip + 0.5 {
                if metadata.unlocked_tuning.can_tune_arbs {
                    let target = (state.arb_front - 2.0).clamp(bounds.arb_front_min, bounds.arb_front_max);
                    return Some(format!("Entry Understeer. Adjust Front ARB to {:.1}.", target));
                }
            } else if rear_slip > front_slip + 0.5 {
                if metadata.unlocked_tuning.can_tune_diff {
                    let target = (state.diff_decel_rear + 4.0).clamp(bounds.diff_decel_rear_min, bounds.diff_decel_rear_max);
                    return Some(format!("Entry Oversteer. Adjust Rear Differential Deceleration to {:.0}%.", target));
                }
            }
        },
        CornerPhase::MidCorner => {
            // Card U2 & O2: Mid-Corner Load Balancing
            if metadata.unlocked_tuning.can_tune_arbs {
                if front_slip > rear_slip + 0.5 {
                    let target = (state.arb_front - 2.0).clamp(bounds.arb_front_min, bounds.arb_front_max);
                    return Some(format!("Mid-Corner Understeer. Adjust Front ARB to {:.1}.", target));
                } else if rear_slip > front_slip + 0.5 {
                    let target = (state.arb_rear - 2.0).clamp(bounds.arb_rear_min, bounds.arb_rear_max);
                    return Some(format!("Mid-Corner Oversteer. Adjust Rear ARB to {:.1}.", target));
                }
            }
        },
        CornerPhase::Exit => {
            if metadata.unlocked_tuning.can_tune_diff {
                // Card B5: Wheel Spin on Exit
                if rear_slip > 2.0 && front_slip < 0.5 {
                    let target = (state.diff_accel_rear - 4.0).clamp(bounds.diff_accel_rear_min, bounds.diff_accel_rear_max);
                    return Some(format!("Wheel Spin on Exit. Adjust Rear Differential Acceleration to {:.0}%.", target));
                }
                // Card U3: Exit Understeer
                if front_slip > rear_slip + 0.5 {
                    let target = (state.diff_accel_front - 4.0).clamp(bounds.diff_accel_front_min, bounds.diff_accel_front_max);
                    return Some(format!("Exit Understeer. Adjust Front Differential Acceleration to {:.0}%.", target));
                }
                // Card O3: Power Oversteer
                if rear_slip > front_slip + 0.5 {
                    let target = (state.diff_accel_rear - 2.0).clamp(bounds.diff_accel_rear_min, bounds.diff_accel_rear_max);
                    return Some(format!("Power Oversteer. Adjust Rear Differential Acceleration to {:.0}%.", target));
                }
            }
        },
        CornerPhase::Straight => {
            // Straight Phase: Top Speed Gearing Protocol
            if metadata.unlocked_tuning.can_tune_gearing {
                // Check if hitting rev limiter early or stagnating.
                // Assuming `sector_data` might have some engine RPM metric. If not, we will rely on current live data which is hard here.
                // However, the rule mandates monitoring RPM. For now we use the averages if available, else we mock the detection logic or skip.
                if sector_data.current_engine_rpm > 8000.0 && sector_data.acceleration_z < 0.05 {
                    let target = (state.final_drive - 0.10).clamp(bounds.final_drive_min, bounds.final_drive_max);
                    return Some(format!("Top Gear Limiter Reached. Adjust Final Drive to {:.2} for Top Speed.", target));
                } else if sector_data.current_engine_rpm < 6000.0 && sector_data.acceleration_z < 0.05 {
                    let target = (state.final_drive + 0.10).clamp(bounds.final_drive_min, bounds.final_drive_max);
                    return Some(format!("Top Gear RPM Stagnation. Adjust Final Drive to {:.2} for Acceleration.", target));
                }
            }
        }
    }
    None
}

pub fn evaluate_lap_time(state: &TuneState) -> Option<String> {
    if state.baseline_lap_time > 0.0 && state.last_lap_time > 0.0 {
        if state.last_lap_time > state.baseline_lap_time + 1.5 {
            return Some("Lap Time Degradation Threshold Exceeded (+1.5s). Revert last tuning adjustment.".to_string());
        }
    }
    None
}
