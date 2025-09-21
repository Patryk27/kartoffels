#![cfg_attr(target_arch = "riscv32", no_std)]

#[cfg(not(target_arch = "riscv32"))]
use std::sync::LazyLock;

#[cfg(not(target_arch = "riscv32"))]
use kartoffels_cpu::Firmware;

#[cfg(not(target_arch = "riscv32"))]
pub struct FirmwareAndSource {
    fw: Firmware,
    src: &'static [u8],
}

#[cfg(not(target_arch = "riscv32"))]
impl FirmwareAndSource {
    pub fn src(&self) -> &'static [u8] {
        self.src
    }
}

#[cfg(not(target_arch = "riscv32"))]
impl From<&FirmwareAndSource> for Firmware {
    fn from(value: &FirmwareAndSource) -> Self {
        value.fw.clone()
    }
}

macro_rules! bots {
    ($(static $id:ident = $name:literal;)*) => {
        $(
            #[cfg(not(target_arch = "riscv32"))]
            pub static $id: LazyLock<FirmwareAndSource> = LazyLock::new(|| {
                let src = include_bytes!(concat!(
                    env!("OUT_DIR"),
                    "/target.riscv/riscv32-kartoffel-bot/release/",
                    $name
                ));

                let fw = Firmware::parse(src).unwrap();

                FirmwareAndSource {
                    src,
                    fw,
                }
            });
        )*
    };
}

bots! {
    static DUMMY = "dummy";
    static ROBERTO = "roberto";

    // Bots for acceptance tests
    static ACC_BREAKPOINT = "acc-breakpoint";
    static ACC_FALL = "acc-fall";
    static ACC_IRQ = "acc-irq";
    static ACC_PANIC = "acc-panic";
    static ACC_RADAR = "acc-radar";
    static ACC_SERIAL = "acc-serial";

    // Bots for challenges
    static CHL_ACYCLIC_MAZE = "chl-acyclic-maze";
    static CHL_DIAMOND_HEIST = "chl-diamond-heist";
    static CHL_DIAMOND_HEIST_GUARD = "chl-diamond-heist-guard";
    static CHL_PERSONAL_ROOMBA = "chl-personal-roomba";

    // Bots for tutorial
    static TUT_01 = "tut-01";
    static TUT_02 = "tut-02";
    static TUT_03 = "tut-03";
    static TUT_04 = "tut-04";
}
