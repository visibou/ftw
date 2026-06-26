use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{self, Cursor};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TelemetryData {
    pub is_race_on: i32,
    pub engine_max_rpm: f32,
    pub engine_idle_rpm: f32,
    pub current_engine_rpm: f32,
    pub acceleration_x: f32,
    pub acceleration_y: f32,
    pub acceleration_z: f32,
    pub velocity_x: f32,
    pub velocity_y: f32,
    pub velocity_z: f32,
    pub angular_velocity_x: f32,
    pub angular_velocity_y: f32,
    pub angular_velocity_z: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub norm_suspension_travel_fl: f32,
    pub norm_suspension_travel_fr: f32,
    pub norm_suspension_travel_rl: f32,
    pub norm_suspension_travel_rr: f32,
    pub tire_slip_ratio_fl: f32,
    pub tire_slip_ratio_fr: f32,
    pub tire_slip_ratio_rl: f32,
    pub tire_slip_ratio_rr: f32,
    pub wheel_rotation_speed_fl: f32,
    pub wheel_rotation_speed_fr: f32,
    pub wheel_rotation_speed_rl: f32,
    pub wheel_rotation_speed_rr: f32,
    pub position_x: f32,
    pub position_y: f32,
    pub position_z: f32,
    pub speed: f32,
    pub power: f32,
    pub torque: f32,
    pub tire_temp_fl: f32,
    pub tire_temp_fr: f32,
    pub tire_temp_rl: f32,
    pub tire_temp_rr: f32,
    pub steer: f32,
    pub current_lap_time: f32,
    pub lap_number: u16,
}

pub fn parse_packet(buffer: &[u8]) -> Result<TelemetryData, io::Error> {
    if buffer.len() < 324 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Buffer too small for telemetry data",
        ));
    }

    let mut cursor = Cursor::new(buffer);

    cursor.set_position(0);
    let is_race_on = cursor.read_i32::<LittleEndian>()?;

    cursor.set_position(8);
    let engine_max_rpm = cursor.read_f32::<LittleEndian>()?;
    let engine_idle_rpm = cursor.read_f32::<LittleEndian>()?;
    let current_engine_rpm = cursor.read_f32::<LittleEndian>()?;

    cursor.set_position(20);
    let acceleration_x = cursor.read_f32::<LittleEndian>()?;
    let acceleration_y = cursor.read_f32::<LittleEndian>()?;
    let acceleration_z = cursor.read_f32::<LittleEndian>()?;

    cursor.set_position(32);
    let velocity_x = cursor.read_f32::<LittleEndian>()?;
    let velocity_y = cursor.read_f32::<LittleEndian>()?;
    let velocity_z = cursor.read_f32::<LittleEndian>()?;

    cursor.set_position(44);
    let angular_velocity_x = cursor.read_f32::<LittleEndian>()?;
    let angular_velocity_y = cursor.read_f32::<LittleEndian>()?;
    let angular_velocity_z = cursor.read_f32::<LittleEndian>()?;

    cursor.set_position(56);
    let yaw = cursor.read_f32::<LittleEndian>()?;
    let pitch = cursor.read_f32::<LittleEndian>()?;
    let roll = cursor.read_f32::<LittleEndian>()?;

    cursor.set_position(68);
    let norm_suspension_travel_fl = cursor.read_f32::<LittleEndian>()?;
    let norm_suspension_travel_fr = cursor.read_f32::<LittleEndian>()?;
    let norm_suspension_travel_rl = cursor.read_f32::<LittleEndian>()?;
    let norm_suspension_travel_rr = cursor.read_f32::<LittleEndian>()?;

    cursor.set_position(84);
    let tire_slip_ratio_fl = cursor.read_f32::<LittleEndian>()?;
    let tire_slip_ratio_fr = cursor.read_f32::<LittleEndian>()?;
    let tire_slip_ratio_rl = cursor.read_f32::<LittleEndian>()?;
    let tire_slip_ratio_rr = cursor.read_f32::<LittleEndian>()?;

    cursor.set_position(100);
    let wheel_rotation_speed_fl = cursor.read_f32::<LittleEndian>()?;
    let wheel_rotation_speed_fr = cursor.read_f32::<LittleEndian>()?;
    let wheel_rotation_speed_rl = cursor.read_f32::<LittleEndian>()?;
    let wheel_rotation_speed_rr = cursor.read_f32::<LittleEndian>()?;

    cursor.set_position(244);
    let position_x = cursor.read_f32::<LittleEndian>()?;
    let position_y = cursor.read_f32::<LittleEndian>()?;
    let position_z = cursor.read_f32::<LittleEndian>()?;

    cursor.set_position(256);
    let speed = cursor.read_f32::<LittleEndian>()?;
    let power = cursor.read_f32::<LittleEndian>()?;
    let torque = cursor.read_f32::<LittleEndian>()?;

    cursor.set_position(268);
    let tire_temp_fl = cursor.read_f32::<LittleEndian>()?;
    let tire_temp_fr = cursor.read_f32::<LittleEndian>()?;
    let tire_temp_rl = cursor.read_f32::<LittleEndian>()?;
    let tire_temp_rr = cursor.read_f32::<LittleEndian>()?;

    cursor.set_position(300);
    let current_lap_time = cursor.read_f32::<LittleEndian>()?;

    cursor.set_position(308);
    let lap_number = cursor.read_u16::<LittleEndian>()?;

    cursor.set_position(315);
    let steer_u8 = cursor.read_u8()?;
    // Normalize 0-255 to -1.0 to 1.0 (where 127 is center)
    let steer = (steer_u8 as f32 - 127.0) / 127.0;

    Ok(TelemetryData {
        is_race_on,
        engine_max_rpm,
        engine_idle_rpm,
        current_engine_rpm,
        acceleration_x,
        acceleration_y,
        acceleration_z,
        velocity_x,
        velocity_y,
        velocity_z,
        angular_velocity_x,
        angular_velocity_y,
        angular_velocity_z,
        yaw,
        pitch,
        roll,
        norm_suspension_travel_fl,
        norm_suspension_travel_fr,
        norm_suspension_travel_rl,
        norm_suspension_travel_rr,
        tire_slip_ratio_fl,
        tire_slip_ratio_fr,
        tire_slip_ratio_rl,
        tire_slip_ratio_rr,
        wheel_rotation_speed_fl,
        wheel_rotation_speed_fr,
        wheel_rotation_speed_rl,
        wheel_rotation_speed_rr,
        position_x,
        position_y,
        position_z,
        speed,
        power,
        torque,
        tire_temp_fl,
        tire_temp_fr,
        tire_temp_rl,
        tire_temp_rr,
        steer,
        current_lap_time,
        lap_number,
    })
}
