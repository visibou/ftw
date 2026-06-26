use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TuningDiscipline {
    TimeAttack,
    Drag,
    Drift,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TuningPhase {
    Clearance,
    Gearing,
    Alignment,
    Damping,
    Differential,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Drivetrain {
    FWD,
    RWD,
    AWD,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct UnlockedTuning {
    pub can_tune_tires: bool,
    pub can_tune_gearing: bool,
    pub can_tune_alignment: bool,
    pub can_tune_arbs: bool,
    pub can_tune_springs: bool,
    pub can_tune_damping: bool,
    pub can_tune_aero_front: bool,
    pub can_tune_aero_rear: bool,
    pub can_tune_brakes: bool,
    pub can_tune_diff: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CarMetadata {
    pub drivetrain: Drivetrain,
    pub gear_count: u8,
    pub unlocked_tuning: UnlockedTuning,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct TuneState {
    pub pressure_front: f32,
    pub pressure_rear: f32,
    pub gear_1: f32,
    pub gear_2: f32,
    pub gear_3: f32,
    pub gear_4: f32,
    pub gear_5: f32,
    pub gear_6: f32,
    pub gear_7: f32,
    pub gear_8: f32,
    pub gear_9: f32,
    pub gear_10: f32,
    pub final_drive: f32,
    pub camber_front: f32,
    pub camber_rear: f32,
    pub toe_front: f32,
    pub toe_rear: f32,
    pub caster: f32,
    pub arb_front: f32,
    pub arb_rear: f32,
    pub springs_front: f32,
    pub springs_rear: f32,
    pub ride_height_front: f32,
    pub ride_height_rear: f32,
    pub rebound_front: f32,
    pub rebound_rear: f32,
    pub bump_front: f32,
    pub bump_rear: f32,
    pub aero_front: f32,
    pub aero_rear: f32,
    pub brake_balance: f32,
    pub brake_pressure: f32,
    pub diff_accel_front: f32,
    pub diff_decel_front: f32,
    pub diff_accel_rear: f32,
    pub diff_decel_rear: f32,
    pub diff_center: f32,
    pub baseline_lap_time: f32,
    pub last_lap_time: f32,
    pub consecutive_redline_sectors: u32,
    pub current_phase: TuningPhase,
    pub discipline: TuningDiscipline,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct TuneBounds {
    pub pressure_front_min: f32,
    pub pressure_front_max: f32,
    pub pressure_rear_min: f32,
    pub pressure_rear_max: f32,
    pub gear_1_min: f32,
    pub gear_1_max: f32,
    pub gear_2_min: f32,
    pub gear_2_max: f32,
    pub gear_3_min: f32,
    pub gear_3_max: f32,
    pub gear_4_min: f32,
    pub gear_4_max: f32,
    pub gear_5_min: f32,
    pub gear_5_max: f32,
    pub gear_6_min: f32,
    pub gear_6_max: f32,
    pub gear_7_min: f32,
    pub gear_7_max: f32,
    pub gear_8_min: f32,
    pub gear_8_max: f32,
    pub gear_9_min: f32,
    pub gear_9_max: f32,
    pub gear_10_min: f32,
    pub gear_10_max: f32,
    pub final_drive_min: f32,
    pub final_drive_max: f32,
    pub camber_front_min: f32,
    pub camber_front_max: f32,
    pub camber_rear_min: f32,
    pub camber_rear_max: f32,
    pub toe_front_min: f32,
    pub toe_front_max: f32,
    pub toe_rear_min: f32,
    pub toe_rear_max: f32,
    pub caster_min: f32,
    pub caster_max: f32,
    pub arb_front_min: f32,
    pub arb_front_max: f32,
    pub arb_rear_min: f32,
    pub arb_rear_max: f32,
    pub springs_front_min: f32,
    pub springs_front_max: f32,
    pub springs_rear_min: f32,
    pub springs_rear_max: f32,
    pub ride_height_front_min: f32,
    pub ride_height_front_max: f32,
    pub ride_height_rear_min: f32,
    pub ride_height_rear_max: f32,
    pub rebound_front_min: f32,
    pub rebound_front_max: f32,
    pub rebound_rear_min: f32,
    pub rebound_rear_max: f32,
    pub bump_front_min: f32,
    pub bump_front_max: f32,
    pub bump_rear_min: f32,
    pub bump_rear_max: f32,
    pub aero_front_min: f32,
    pub aero_front_max: f32,
    pub aero_rear_min: f32,
    pub aero_rear_max: f32,
    pub brake_balance_min: f32,
    pub brake_balance_max: f32,
    pub brake_pressure_min: f32,
    pub brake_pressure_max: f32,
    pub diff_accel_front_min: f32,
    pub diff_accel_front_max: f32,
    pub diff_decel_front_min: f32,
    pub diff_decel_front_max: f32,
    pub diff_accel_rear_min: f32,
    pub diff_accel_rear_max: f32,
    pub diff_decel_rear_min: f32,
    pub diff_decel_rear_max: f32,
    pub diff_center_min: f32,
    pub diff_center_max: f32,
}

pub fn update_camber(state: &mut TuneState, bounds: &TuneBounds, delta: f32, is_front: bool) -> String {
    if is_front {
        let new_camber = (state.camber_front + delta).clamp(bounds.camber_front_min, bounds.camber_front_max);
        state.camber_front = new_camber;
        format!("Change Front Camber to {:.1}", new_camber)
    } else {
        let new_camber = (state.camber_rear + delta).clamp(bounds.camber_rear_min, bounds.camber_rear_max);
        state.camber_rear = new_camber;
        format!("Change Rear Camber to {:.1}", new_camber)
    }
}

pub fn advance_to_alignment(state: &mut TuneState) -> String {
    state.current_phase = TuningPhase::Alignment;
    "Phase 1 Complete. Moving to Alignment.".to_string()
}
