use super::triadic::Triadic;
use crate::data_types::triadic_type::Ttypes;

#[derive(Clone, Copy)]
pub struct TU32 {
    value: u32,
    deg: Triadic,
}

impl TU32 {
    pub fn new(val: u32, d: Triadic) -> Self {
        TU32 { value: val, deg: d }
    }

    pub fn set_value(&mut self, val: u32) {
        self.value = val;
    }
    pub fn set_degree(&mut self, d: Triadic) {
        self.deg = d;
    }

    pub fn copy(&self) -> Self {
        TU32 {
            value: self.value,
            deg: self.deg,
        }
    }
}

impl Default for TU32 {
    fn default() -> Self {
        Self {
            value: 0,
            deg: Triadic::default(),
        }
    }
}

impl Ttypes for TU32 {
    type ValType = u32;
    fn get_value(&self) -> Self::ValType {
        self.value
    }
    fn get_degree(&self) -> Triadic {
        self.deg
    }
}
