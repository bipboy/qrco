//! WASM type wrappers

use super::{CoreEcc, CoreMask, CoreVersion};
use wasm_bindgen::prelude::*;

/// QR Code Version (1-40)
#[wasm_bindgen]
#[derive(Clone, Copy)]
pub struct Version(pub(crate) CoreVersion);

#[wasm_bindgen]
impl Version {
    #[wasm_bindgen(constructor)]
    pub fn new(value: u8) -> Version {
        Version(CoreVersion::new(value))
    }

    #[wasm_bindgen(js_name = value)]
    pub fn value(&self) -> u8 {
        self.0.value()
    }

    #[wasm_bindgen(js_name = min)]
    pub fn min() -> Version {
        Version(CoreVersion::MIN)
    }

    #[wasm_bindgen(js_name = max)]
    pub fn max() -> Version {
        Version(CoreVersion::MAX)
    }
}

impl From<Version> for CoreVersion {
    fn from(v: Version) -> Self {
        v.0
    }
}

impl From<CoreVersion> for Version {
    fn from(v: CoreVersion) -> Self {
        Version(v)
    }
}

/// Mask Pattern (0-7)
#[wasm_bindgen]
#[derive(Clone, Copy)]
pub struct Mask(pub(crate) CoreMask);

#[wasm_bindgen]
impl Mask {
    #[wasm_bindgen(constructor)]
    pub fn new(value: u8) -> Mask {
        Mask(CoreMask::new(value))
    }

    #[wasm_bindgen(js_name = value)]
    pub fn value(&self) -> u8 {
        self.0.value()
    }

    #[wasm_bindgen(js_name = min)]
    pub fn min() -> Mask {
        Mask(CoreMask::MIN)
    }

    #[wasm_bindgen(js_name = max)]
    pub fn max() -> Mask {
        Mask(CoreMask::MAX)
    }
}

impl From<Mask> for CoreMask {
    fn from(m: Mask) -> Self {
        m.0
    }
}

impl From<CoreMask> for Mask {
    fn from(m: CoreMask) -> Self {
        Mask(m)
    }
}

/// Error Correction Level
#[wasm_bindgen]
#[derive(Clone, Copy)]
pub enum Ecc {
    Low = 0,
    Medium = 1,
    Quartile = 2,
    High = 3,
}

impl From<Ecc> for CoreEcc {
    fn from(ecc: Ecc) -> Self {
        match ecc {
            Ecc::Low => CoreEcc::Low,
            Ecc::Medium => CoreEcc::Medium,
            Ecc::Quartile => CoreEcc::Quartile,
            Ecc::High => CoreEcc::High,
        }
    }
}

impl From<CoreEcc> for Ecc {
    fn from(ecc: CoreEcc) -> Self {
        match ecc {
            CoreEcc::Low => Ecc::Low,
            CoreEcc::Medium => Ecc::Medium,
            CoreEcc::Quartile => Ecc::Quartile,
            CoreEcc::High => Ecc::High,
        }
    }
}
