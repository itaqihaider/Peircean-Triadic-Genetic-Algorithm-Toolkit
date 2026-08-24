use std::collections::HashMap;

use crate::{
    data_types::{
        t_bool::TBool, t_char::TChar, t_f32::TF32, t_i32::TI32, t_string::TString, triadic::Triadic,
    },
    operators::triadic_op::{TriadicLogicalOp, TriadicStringOp},
    t_enum::Degree,
    t_print::Print,
};

#[derive(Clone, PartialEq)]
pub enum RDataType {
    Float(TF32),
    String(TString),
    Integer(TI32),
    Char(TChar),
    Bool(TBool),
    Empty,
}

#[derive(Clone)]
pub struct TRow {
    data: HashMap<TString, RDataType>,
    degree: Triadic,
}

impl TRow {
    pub fn new() -> TRow {
        TRow {
            data: HashMap::<TString, RDataType>::new(),
            degree: Triadic::new(crate::t_enum::Degree::T),
        }
    }

    pub fn get_row(&self) -> HashMap<TString, RDataType> {
        self.data.clone()
    }

    pub fn get_degree(&self) -> Triadic {
        self.degree
    }

    pub fn set_degree(&mut self, d: &Triadic) {
        self.degree = *d;
    }

    pub fn insert(&mut self, name: &TString, val: &RDataType) {
        self.data.insert(name.clone(), val.clone());
        match val {
            RDataType::Float(tf32) => {
                let t = TF32::new(0.0, self.get_degree());
                self.set_degree(&t.tand_1(*tf32));
            }
            RDataType::String(tstring) => {
                let t = TString::new("".to_string(), self.get_degree());
                self.set_degree(&t.tand_1(tstring));
            }
            RDataType::Integer(ti32) => {
                let t = TI32::new(0, self.get_degree());
                self.set_degree(&t.tand_1(*ti32));
            }
            RDataType::Char(c) => {
                let t = TChar::new('0', self.get_degree());
                self.set_degree(&t.tand_1(*c));
            }
            RDataType::Bool(b) => {
                let t = TBool::new(true, self.get_degree());
                self.set_degree(&t.tand_1(*b));
            }
            _ => {
                self.set_degree(&Triadic::default());
            }
        }
    }

    pub fn get_value(&self, name: &TString) -> Option<RDataType> {
        if let Some(val) = self.data.get(&name) {
            return Some(val.clone());
        }
        return None;
    }

    pub fn print_row(&self) {
        for (k, v) in self.data.iter() {
            print!("Name: ");
            k.t_print();
            print!("Value: ");
            match v {
                RDataType::Float(tf32) => tf32.t_print(),
                RDataType::String(tstring) => tstring.t_print(),
                RDataType::Integer(ti32) => ti32.t_print(),
                RDataType::Char(c) => c.t_print(),
                RDataType::Bool(b) => b.t_print(),
                _ => print!("None"),
            }
        }
        print!("Degree of TRow: ");
        self.degree.t_print();
    }

    pub fn remove_val(&mut self, name: &TString) {
        self.data.remove(name);
        self.set_degree(&Triadic::new(Degree::T));
        for (_k, v) in self.data.clone() {
            match v {
                RDataType::Float(tf32) => {
                    let t = TF32::new(0.0, self.get_degree());
                    self.set_degree(&t.tand_1(tf32));
                }
                RDataType::String(tstring) => {
                    let t = TString::new("".to_string(), self.get_degree());
                    self.set_degree(&t.tand_1(&tstring));
                }
                RDataType::Integer(ti32) => {
                    let t = TI32::new(0, self.get_degree());
                    self.set_degree(&t.tand_1(ti32));
                }
                RDataType::Char(c) => {
                    let t = TChar::new('0', self.get_degree());
                    self.set_degree(&t.tand_1(c));
                }
                RDataType::Bool(b) => {
                    let t = TBool::new(true, self.get_degree());
                    self.set_degree(&t.tand_1(b));
                }
                _ => {
                    self.set_degree(&Triadic::default());
                }
            }
        }
    }
}
