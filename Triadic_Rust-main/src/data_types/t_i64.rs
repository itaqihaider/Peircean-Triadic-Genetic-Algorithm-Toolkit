use super::triadic::Triadic;
use crate::data_types::triadic_type::Ttypes;

#[derive(Clone, Copy)]
pub struct TI64 {
    value: i64,
    deg: Triadic,
}

impl TI64 {
    pub fn new(val: i64, d: Triadic) -> Self {
        TI64 { value: val, deg: d }
    }

    pub fn set_value(&mut self, val: i64) {
        self.value = val;
    }
    pub fn set_degree(&mut self, d: Triadic) {
        self.deg = d;
    }

    pub fn copy(&self) -> Self {
        TI64 {
            value: self.value,
            deg: self.deg,
        }
    }
}

impl Default for TI64 {
    fn default() -> Self {
        Self {
            value: 0,
            deg: Triadic::default(),
        }
    }
}

impl Ttypes for TI64 {
    type ValType = i64;
    fn get_value(&self) -> Self::ValType {
        self.value
    }
    fn get_degree(&self) -> Triadic {
        self.deg
    }
}
