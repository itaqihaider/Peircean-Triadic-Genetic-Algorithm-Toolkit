use super::triadic::Triadic;
use crate::data_types::triadic_type::Ttypes;

#[derive(Clone, Copy)]
pub struct TU64 {
    value: u64,
    deg: Triadic,
}

impl TU64 {
    pub fn new(val: u64, d: Triadic) -> Self {
        TU64 { value: val, deg: d }
    }

    pub fn set_value(&mut self, val: u64) {
        self.value = val;
    }
    pub fn set_degree(&mut self, d: Triadic) {
        self.deg = d;
    }

    pub fn copy(&self) -> Self {
        TU64 {
            value: self.value,
            deg: self.deg,
        }
    }
}

impl Default for TU64 {
    fn default() -> Self {
        Self {
            value: 0,
            deg: Triadic::default(),
        }
    }
}

impl Ttypes for TU64 {
    type ValType = u64;
    fn get_value(&self) -> Self::ValType {
        self.value
    }
    fn get_degree(&self) -> Triadic {
        self.deg
    }
}
