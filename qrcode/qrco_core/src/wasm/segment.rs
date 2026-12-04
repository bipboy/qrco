//! Segment WASM wrapper

use super::CoreSegment;
use wasm_bindgen::prelude::*;

/// Data segment for QR code encoding
#[wasm_bindgen]
pub struct Segment {
    pub(crate) inner: CoreSegment,
}

#[wasm_bindgen]
impl Segment {
    /// Create segment from binary data (byte mode)
    #[wasm_bindgen(js_name = makeBytes)]
    pub fn make_bytes(data: &[u8]) -> Segment {
        Segment {
            inner: CoreSegment::make_bytes(data),
        }
    }

    /// Create segment from numeric string
    #[wasm_bindgen(js_name = makeNumeric)]
    pub fn make_numeric(text: &str) -> Segment {
        Segment {
            inner: CoreSegment::make_numeric(text),
        }
    }

    /// Create segment from alphanumeric string
    #[wasm_bindgen(js_name = makeAlphanumeric)]
    pub fn make_alphanumeric(text: &str) -> Segment {
        Segment {
            inner: CoreSegment::make_alphanumeric(text),
        }
    }

    /// Create optimal segments from text
    #[wasm_bindgen(js_name = makeSegments)]
    pub fn make_segments(text: &str) -> Vec<Segment> {
        CoreSegment::make_segments(text)
            .into_iter()
            .map(|s| Segment { inner: s })
            .collect()
    }
}

impl Segment {
    pub fn inner(&self) -> &CoreSegment {
        &self.inner
    }

    pub fn into_inner(self) -> CoreSegment {
        self.inner
    }
}
