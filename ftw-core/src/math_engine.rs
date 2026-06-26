use crate::binning::Sector;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum CornerPhase {
    Straight,
    Braking,
    TurnIn,
    MidCorner,
    Exit,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct SectorAverages {
    pub tire_temp_fl: f32,
    pub tire_temp_fr: f32,
    pub tire_temp_rl: f32,
    pub tire_temp_rr: f32,
    pub norm_suspension_travel_fl: f32,
    pub norm_suspension_travel_fr: f32,
    pub norm_suspension_travel_rl: f32,
    pub norm_suspension_travel_rr: f32,
    pub speed: f32,
    pub current_engine_rpm: f32,
    pub engine_max_rpm: f32,
    pub tire_slip_ratio_fl: f32,
    pub tire_slip_ratio_fr: f32,
    pub tire_slip_ratio_rl: f32,
    pub tire_slip_ratio_rr: f32,
    pub wheel_rotation_speed_fl: f32,
    pub wheel_rotation_speed_fr: f32,
    pub wheel_rotation_speed_rl: f32,
    pub wheel_rotation_speed_rr: f32,
    pub acceleration_x: f32,
    pub acceleration_z: f32,
    pub steer: f32,
    pub detected_phase: CornerPhase,
}

pub fn calculate_sector_averages(sector: &Sector) -> Option<SectorAverages> {
    if sector.telemetry.is_empty() {
        return None;
    }

    let mut speeds: Vec<f32> = sector.telemetry.iter().map(|t| t.speed).collect();
    speeds.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    
    let median_speed = if speeds.is_empty() {
        return None;
    } else {
        speeds[speeds.len() / 2]
    };

    let min_allowed_speed = median_speed * 0.85; // -15%
    let max_allowed_speed = median_speed * 1.15; // +15%

    let valid_telemetry: Vec<_> = sector.telemetry.iter()
        .filter(|t| t.speed >= min_allowed_speed && t.speed <= max_allowed_speed)
        .collect();

    if valid_telemetry.is_empty() {
        return None;
    }

    let count = valid_telemetry.len() as f32;
    
    let mut sum_temp_fl = 0.0;
    let mut sum_temp_fr = 0.0;
    let mut sum_temp_rl = 0.0;
    let mut sum_temp_rr = 0.0;
    let mut sum_susp_fl = 0.0;
    let mut sum_susp_fr = 0.0;
    let mut sum_susp_rl = 0.0;
    let mut sum_susp_rr = 0.0;
    let mut sum_speed = 0.0;
    let mut sum_current_engine_rpm = 0.0;
    let mut sum_engine_max_rpm = 0.0;
    let mut sum_tire_slip_ratio_fl = 0.0;
    let mut sum_tire_slip_ratio_fr = 0.0;
    let mut sum_tire_slip_ratio_rl = 0.0;
    let mut sum_tire_slip_ratio_rr = 0.0;
    let mut sum_wheel_rot_fl = 0.0;
    let mut sum_wheel_rot_fr = 0.0;
    let mut sum_wheel_rot_rl = 0.0;
    let mut sum_wheel_rot_rr = 0.0;
    let mut sum_acceleration_x = 0.0;
    let mut sum_acceleration_z = 0.0;
    let mut sum_steer = 0.0;

    for t in &valid_telemetry {
        sum_temp_fl += t.tire_temp_fl;
        sum_temp_fr += t.tire_temp_fr;
        sum_temp_rl += t.tire_temp_rl;
        sum_temp_rr += t.tire_temp_rr;
        sum_susp_fl += t.norm_suspension_travel_fl;
        sum_susp_fr += t.norm_suspension_travel_fr;
        sum_susp_rl += t.norm_suspension_travel_rl;
        sum_susp_rr += t.norm_suspension_travel_rr;
        sum_speed += t.speed;
        sum_current_engine_rpm += t.current_engine_rpm;
        sum_engine_max_rpm += t.engine_max_rpm;
        sum_tire_slip_ratio_fl += t.tire_slip_ratio_fl;
        sum_tire_slip_ratio_fr += t.tire_slip_ratio_fr;
        sum_tire_slip_ratio_rl += t.tire_slip_ratio_rl;
        sum_tire_slip_ratio_rr += t.tire_slip_ratio_rr;
        sum_wheel_rot_fl += t.wheel_rotation_speed_fl;
        sum_wheel_rot_fr += t.wheel_rotation_speed_fr;
        sum_wheel_rot_rl += t.wheel_rotation_speed_rl;
        sum_wheel_rot_rr += t.wheel_rotation_speed_rr;
        sum_acceleration_x += t.acceleration_x;
        sum_acceleration_z += t.acceleration_z;
        sum_steer += t.steer;
    }

    let avg_steer = sum_steer / count;
    let avg_acceleration_x = sum_acceleration_x / count;
    let avg_acceleration_z = sum_acceleration_z / count;

    let start_steer = valid_telemetry.first().unwrap().steer.abs();
    let end_steer = valid_telemetry.last().unwrap().steer.abs();
    let steer_is_increasing = end_steer > start_steer;

    let steer_near_zero = avg_steer.abs() < 0.1;
    let high_lateral_g = avg_acceleration_x.abs() > 0.5;
    let accel_near_zero = avg_acceleration_z.abs() < 0.1;

    let detected_phase = if avg_acceleration_z < -0.2 && steer_near_zero {
        CornerPhase::Braking
    } else if avg_acceleration_z < -0.1 && steer_is_increasing {
        CornerPhase::TurnIn
    } else if accel_near_zero && high_lateral_g {
        CornerPhase::MidCorner
    } else if avg_acceleration_z > 0.1 && high_lateral_g {
        CornerPhase::Exit
    } else {
        CornerPhase::Straight
    };

    Some(SectorAverages {
        tire_temp_fl: sum_temp_fl / count,
        tire_temp_fr: sum_temp_fr / count,
        tire_temp_rl: sum_temp_rl / count,
        tire_temp_rr: sum_temp_rr / count,
        norm_suspension_travel_fl: sum_susp_fl / count,
        norm_suspension_travel_fr: sum_susp_fr / count,
        norm_suspension_travel_rl: sum_susp_rl / count,
        norm_suspension_travel_rr: sum_susp_rr / count,
        speed: sum_speed / count,
        current_engine_rpm: sum_current_engine_rpm / count,
        engine_max_rpm: sum_engine_max_rpm / count,
        tire_slip_ratio_fl: sum_tire_slip_ratio_fl / count,
        tire_slip_ratio_fr: sum_tire_slip_ratio_fr / count,
        tire_slip_ratio_rl: sum_tire_slip_ratio_rl / count,
        tire_slip_ratio_rr: sum_tire_slip_ratio_rr / count,
        wheel_rotation_speed_fl: sum_wheel_rot_fl / count,
        wheel_rotation_speed_fr: sum_wheel_rot_fr / count,
        wheel_rotation_speed_rl: sum_wheel_rot_rl / count,
        wheel_rotation_speed_rr: sum_wheel_rot_rr / count,
        acceleration_x: avg_acceleration_x,
        acceleration_z: avg_acceleration_z,
        steer: avg_steer,
        detected_phase,
    })
}
