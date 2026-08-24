use super::triadic::Triadic;
use crate::data_types::triadic_type::Ttypes;

#[derive(Clone, Copy, PartialEq)]
pub struct TI32 {
    value: i32,
    deg: Triadic,
}

impl TI32 {
    pub fn new(val: i32, d: Triadic) -> Self {
        TI32 { value: val, deg: d }
    }

    pub fn set_value(&mut self, val: i32) {
        self.value = val;
    }
    pub fn set_degree(&mut self, d: Triadic) {
        self.deg = d;
    }

    pub fn copy(&self) -> Self {
        TI32 {
            value: self.value,
            deg: self.deg,
        }
    }
}

impl Default for TI32 {
    fn default() -> Self {
        Self {
            value: 0,
            deg: Triadic::default(),
        }
    }
}

impl Ttypes for TI32 {
    type ValType = i32;
    fn get_value(&self) -> Self::ValType {
        self.value
    }
    fn get_degree(&self) -> Triadic {
        self.deg
    }
}
