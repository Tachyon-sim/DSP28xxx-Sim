//! DSP2803x GPIO addresses (word addresses).

/// GPIO Port A Control Register
pub const GPACTRL: u64 = 0x6F80;
/// GPIO Port A Qualification Control Register
pub const GPAQSEL1: u64 = 0x6F82;
/// GPIO Port A MUX1 Register
pub const GPAMUX1: u64 = 0x6F86;
/// GPIO Port A MUX2 Register
pub const GPAMUX2: u64 = 0x6F88;
/// GPIO Port A Direction Register
pub const GPADIR: u64 = 0x6F8A;
/// GPIO Port A Pull-Up Disable Register
pub const GPAPUD: u64 = 0x6F8C;

/// GPIO Port A Data Register
pub const GPADAT: u64 = 0x6FC0;
/// GPIO Port A Set Register
pub const GPASET: u64 = 0x6FC4;
/// GPIO Port A Clear Register
pub const GPACLEAR: u64 = 0x6FC6;
/// GPIO Port A Toggle Register
pub const GPATOGGLE: u64 = 0x6FC8;

/// GPIO Port B Data Register
pub const GPBDAT: u64 = 0x6FE0;
