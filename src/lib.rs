#![no_std]

pub mod link {
    pub const NCM_MAC: [u8; 6] = [0x02, 0xDE, 0xAD, 0xBE, 0xEF, 0x01];
    pub const NCM_HOST_MAC: [u8; 6] = [0x02, 0xDE, 0xAD, 0xBE, 0xEF, 0x02];
    pub const NET_IP: [u8; 4] = [192, 168, 7, 1];
    pub const DHCP_LEASE_IP: [u8; 4] = [192, 168, 7, 20];
    pub const TELE_PORT: u16 = 5761;
}

pub mod params {
    use num_enum::TryFromPrimitive;
    use strum_macros::{EnumCount, EnumIter};

    #[derive(Debug, EnumIter, Eq, PartialEq, Clone, Copy, TryFromPrimitive, EnumCount)]
    #[repr(u8)]
    pub enum ParamId {
        // --- Rate PID (roll / pitch) ---
        RateKp = 0,
        RateKi,
        RateKd,
        // --- Yaw PID ---
        YawKp,
        YawKi,
        YawKd,
        // --- Altitude PID ---
        AltKp,
        AltKi,
        AltKd,
        // --- Attitude & fusion ---
        AngleP,
        AhrsBeta,
        // --- Filters ---
        DFilterHz,
        AltDFilterHz,
        // --- Limits ---
        PidLimitMin,
        PidLimitMax,
        PidILimit,
        MaxLeanAngle,
        YawRate,
        // --- Altitude estimator ---
        TauAlt,
        TauVel,
        AzFilterHz,
        // --- Gates & power ---
        ITermThrottleLimit,
        MaxPower,
    }

    impl ParamId {
        pub const COUNT: usize = <Self as strum::EnumCount>::COUNT;

        pub const fn name(&self) -> &'static str {
            match self {
                ParamId::RateKp => "rate.kp",
                ParamId::RateKi => "rate.ki",
                ParamId::RateKd => "rate.kd",
                ParamId::YawKp => "yaw.kp",
                ParamId::YawKi => "yaw.ki",
                ParamId::YawKd => "yaw.kd",
                ParamId::AltKp => "alt.kp",
                ParamId::AltKi => "alt.ki",
                ParamId::AltKd => "alt.kd",
                ParamId::AngleP => "angle.p",
                ParamId::AhrsBeta => "ahrs.beta",
                ParamId::DFilterHz => "filter.d_hz",
                ParamId::AltDFilterHz => "filter.alt_d_hz",
                ParamId::PidLimitMin => "limit.pid_min",
                ParamId::PidLimitMax => "limit.pid_max",
                ParamId::PidILimit => "limit.i",
                ParamId::MaxLeanAngle => "limit.lean_deg",
                ParamId::YawRate => "limit.yaw_rate_deg",
                ParamId::TauAlt => "estimator.tau_alt",
                ParamId::TauVel => "estimator.tau_vel",
                ParamId::AzFilterHz => "estimator.az_hz",
                ParamId::ITermThrottleLimit => "gate.i_term_thr",
                ParamId::MaxPower => "power.max",
            }
        }

        pub const fn desc(&self) -> &'static str {
            match self {
                ParamId::RateKp => "Roll/pitch rate P - how hard motors chase a rate target",
                ParamId::RateKi => "Roll/pitch rate I - removes steady-state tracking error",
                ParamId::RateKd => "Roll/pitch rate D - damping; too much amplifies noise",
                ParamId::YawKp => "Yaw rate P - how hard motors chase a rate target",
                ParamId::YawKi => "Yaw rate I - removes steady-state tracking error",
                ParamId::YawKd => "Yaw rate D - damping; too much amplifies noise",
                ParamId::AltKp => "Altitude P - climb/descend response around hover",
                ParamId::AltKi => "Altitude I - holds altitude against sink",
                ParamId::AltKd => "Altitude D - damping on climb/descend",
                ParamId::AngleP => "Tilt error -> rate target; higher = snappier self-level",
                ParamId::AhrsBeta => "Madgwick gain: high = fast but noisy, low = smooth but slow",
                ParamId::DFilterHz => "Low-pass on rate D-term - lower is smoother, adds lag",
                ParamId::AltDFilterHz => {
                    "Low-pass on altitude D-term - lower is smoother, adds lag"
                }
                ParamId::PidLimitMin => "PID output clamp low - limits negative push",
                ParamId::PidLimitMax => "PID output clamp high - limits positive push",
                ParamId::PidILimit => "Integrator clamp - anti-windup ceiling",
                ParamId::MaxLeanAngle => "Max tilt at full stick (deg)",
                ParamId::YawRate => "Max yaw rate at full stick (deg/s)",
                ParamId::TauAlt => {
                    "Baro correction time for altitude (s) - smaller locks faster, noisier"
                }
                ParamId::TauVel => {
                    "Baro correction time for velocity (s) - smaller locks faster, noisier"
                }
                ParamId::AzFilterHz => {
                    "AccZ low-pass before integration - lower = smoother but laggier"
                }
                ParamId::ITermThrottleLimit => {
                    "Integrator only active above this throttle fraction"
                }
                ParamId::MaxPower => "Hard ceiling on motor output",
            }
        }

        pub const fn min(&self) -> f32 {
            match self {
                ParamId::RateKp
                | ParamId::RateKi
                | ParamId::YawKp
                | ParamId::YawKi
                | ParamId::AltKp
                | ParamId::AltKi => 0.0,
                ParamId::RateKd | ParamId::YawKd => 0.0,
                ParamId::AltKd => 0.0,
                ParamId::AngleP => 0.0,
                ParamId::AhrsBeta => 0.0,
                ParamId::DFilterHz => 5.0,
                ParamId::AltDFilterHz => 1.0,
                ParamId::PidLimitMin => -1.0,
                ParamId::PidLimitMax => 0.0,
                ParamId::PidILimit => 0.0,
                ParamId::MaxLeanAngle => 5.0,
                ParamId::YawRate => 10.0,
                ParamId::TauAlt => 0.05,
                ParamId::TauVel => 0.5,
                ParamId::AzFilterHz => 1.0,
                ParamId::ITermThrottleLimit => 0.0,
                ParamId::MaxPower => 0.1,
            }
        }

        pub const fn max(&self) -> f32 {
            match self {
                ParamId::RateKp
                | ParamId::RateKi
                | ParamId::YawKp
                | ParamId::YawKi
                | ParamId::AltKp
                | ParamId::AltKi => 2.0,
                ParamId::RateKd | ParamId::YawKd => 0.01,
                ParamId::AltKd => 0.2,
                ParamId::AngleP => 20.0,
                ParamId::AhrsBeta => 1.0,
                ParamId::DFilterHz => 500.0,
                ParamId::AltDFilterHz => 200.0,
                ParamId::PidLimitMin => 0.0,
                ParamId::PidLimitMax => 1.0,
                ParamId::PidILimit => 1.0,
                ParamId::MaxLeanAngle => 80.0,
                ParamId::YawRate => 720.0,
                ParamId::TauAlt => 5.0,
                ParamId::TauVel => 30.0,
                ParamId::AzFilterHz => 100.0,
                ParamId::ITermThrottleLimit => 0.5,
                ParamId::MaxPower => 0.6,
            }
        }
    }
}

pub mod telemetry {
    use crate::params::ParamId;
    use num_enum::TryFromPrimitive;
    use strum_macros::{AsRefStr, EnumIter};

    pub const TELE_MAX_VALUES: usize = 9;
    pub const TELE_FRAME_SIZE: usize = 2 + TELE_MAX_VALUES * 4;

    pub const TELE_START: u8 = 0xAA;
    pub const PARAM_VALUE_START: u8 = 0xAB;

    pub const CMD_DUMP_FLASH: u8 = 0x01;
    pub const CMD_SET_PARAM: u8 = 0x02;
    pub const CMD_GET_PARAMS: u8 = 0x03;

    #[derive(Debug, EnumIter, AsRefStr, Eq, PartialEq, Clone, Copy, TryFromPrimitive)]
    #[repr(u8)]
    pub enum Mode {
        None = 0,
        Imu,
        Rc,
        Attitude,
        Pid,
        Mix,
        Dshot,
    }

    impl Mode {
        pub const fn value_count(self) -> usize {
            match self {
                Mode::None => 0,
                Mode::Imu => 6,
                Mode::Rc => 8,
                Mode::Attitude => 4,
                Mode::Pid => 8,
                Mode::Mix | Mode::Dshot => 4,
            }
        }

        pub const fn labels(self) -> &'static [&'static str] {
            match self {
                Mode::None => &[],
                Mode::Imu => &["gyr(x)", "gyr(y)", "gyr(z)", "acc(x)", "acc(y)", "acc(z)"],
                Mode::Rc => &[
                    "Roll",
                    "Pitch",
                    "Yaw",
                    "Throttle",
                    "Arming",
                    "Alt Hold",
                    "Bbox Record",
                    "Bbox Flush",
                ],
                Mode::Attitude => &["roll", "pitch", "yaw", "alt"],
                Mode::Pid => &[
                    "roll", "pitch", "yaw", "alt", "roll_i", "pitch_i", "yaw_i", "alt_i",
                ],
                Mode::Mix | Mode::Dshot => &[
                    "M1(Front Right)",
                    "M2(Back Left)",
                    "M3(Front Left)",
                    "M4(Back Right)",
                ],
            }
        }
    }

    #[derive(Copy, Clone, PartialEq, Debug)]
    pub enum Command {
        SetTelemetryMode(Mode),
        DumpFlash,
        SetParam(ParamId, f32),
        GetParams,
    }

    impl Command {
        pub const WIRE_MAX_LEN: usize = 6;

        pub fn wire_len(&self) -> usize {
            match self {
                Command::SetParam(..) => Self::WIRE_MAX_LEN,
                _ => 1,
            }
        }

        pub fn to_wire(&self, buf: &mut [u8; Self::WIRE_MAX_LEN]) -> usize {
            match self {
                Command::SetTelemetryMode(mode) => {
                    buf[0] = (*mode as u8) << 4;
                    1
                }
                Command::DumpFlash => {
                    buf[0] = CMD_DUMP_FLASH;
                    1
                }
                Command::SetParam(id, value) => {
                    buf[0] = CMD_SET_PARAM;
                    buf[1] = *id as u8;
                    buf[2..6].copy_from_slice(&value.to_le_bytes());
                    6
                }
                Command::GetParams => {
                    buf[0] = CMD_GET_PARAMS;
                    1
                }
            }
        }

        pub fn parse(data: &[u8]) -> Option<Command> {
            let head = *data.first()?;
            match head {
                b if b & 0x0F == 0x0 => Mode::try_from(head >> 4)
                    .ok()
                    .map(Command::SetTelemetryMode),
                CMD_DUMP_FLASH => Some(Command::DumpFlash),
                CMD_SET_PARAM if data.len() >= 6 => {
                    let id = ParamId::try_from(data[1]).ok()?;
                    let value = f32::from_le_bytes([data[2], data[3], data[4], data[5]]);
                    Some(Command::SetParam(id, value))
                }
                CMD_GET_PARAMS => Some(Command::GetParams),
                _ => None,
            }
        }
    }
}
