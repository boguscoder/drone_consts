#![no_std]

pub mod telemetry {
    use num_enum::TryFromPrimitive;
    use strum_macros::{AsRefStr, EnumIter};

    pub const TELE_MAX_VALUES: usize = 9;
    pub const TELE_FRAME_SIZE: usize = 2 + TELE_MAX_VALUES * 4;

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

    #[derive(Copy, Clone, PartialEq, Eq, Debug)]
    pub enum Command {
        SetTelemetryMode(Mode),
        DumpFlash,
    }

    impl From<Command> for u8 {
        fn from(val: Command) -> u8 {
            match val {
                Command::SetTelemetryMode(cat) => (cat as u8) << 4,
                Command::DumpFlash => 0x01,
            }
        }
    }

    impl TryFrom<u8> for Command {
        type Error = &'static str;

        fn try_from(val: u8) -> Result<Self, Self::Error> {
            match val & 0x0F {
                0x00 => {
                    let cat = Mode::try_from(val >> 4).map_err(|_| "Invalid Category")?;
                    Ok(Command::SetTelemetryMode(cat))
                }
                0x01 => {
                    if (val >> 4) != 0 {
                        return Err("DumpFlash expects no payload");
                    }
                    Ok(Command::DumpFlash)
                }
                _ => Err("Unknown Command ID"),
            }
        }
    }
}
