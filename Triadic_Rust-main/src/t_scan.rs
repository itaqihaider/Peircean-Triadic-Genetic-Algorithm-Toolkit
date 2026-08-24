use crate::data_types::t_bool::TBool;
use crate::data_types::t_char::TChar;
use crate::data_types::t_f32::TF32;
use crate::data_types::t_f64::TF64;
use crate::data_types::t_string::TString;
use crate::data_types::triadic::Triadic;
use crate::data_types::{t_i128::TI128, t_i16::TI16, t_i32::TI32, t_i64::TI64, t_i8::TI8};
use crate::data_types::{t_u128::TU128, t_u16::TU16, t_u32::TU32, t_u64::TU64, t_u8::TU8};
use crate::t_enum;
use std::io;
use t_enum::Degree;

pub trait Scan {
    fn t_scan(&mut self);
}

impl Scan for Triadic {
    fn t_scan(&mut self) {
        let mut d: Degree = Degree::L;
        t_enum::t_scan(&mut d);
        self.set_value(d);
    }
}

impl Scan for TI8 {
    fn t_scan(&mut self) {
        let mut d = Triadic::default();
        println!("Value: ");

        let mut val = String::new();
        io::stdin()
            .read_line(&mut val)
            .expect("Failed to read line");

        let num: i8 = val.trim().parse().expect("Please enter a valid integer");
        self.set_value(num);

        d.t_scan();
    }
}

impl Scan for TI16 {
    fn t_scan(&mut self) {
        let mut d = Triadic::default();
        println!("Value: ");

        let mut val = String::new();
        io::stdin()
            .read_line(&mut val)
            .expect("Failed to read line");

        let num: i16 = val.trim().parse().expect("Please enter a valid integer");
        self.set_value(num);

        d.t_scan();
    }
}

impl Scan for TI32 {
    fn t_scan(&mut self) {
        let mut d = Triadic::default();
        println!("Value: ");

        let mut val = String::new();
        io::stdin()
            .read_line(&mut val)
            .expect("Failed to read line");

        let num: i32 = val.trim().parse().expect("Please enter a valid integer");
        self.set_value(num);

        d.t_scan();
    }
}

impl Scan for TI64 {
    fn t_scan(&mut self) {
        let mut d = Triadic::default();
        println!("Value: ");

        let mut val = String::new();
        io::stdin()
            .read_line(&mut val)
            .expect("Failed to read line");

        let num: i64 = val.trim().parse().expect("Please enter a valid integer");
        self.set_value(num);

        d.t_scan();
    }
}

impl Scan for TI128 {
    fn t_scan(&mut self) {
        let mut d = Triadic::default();
        println!("Value: ");

        let mut val = String::new();
        io::stdin()
            .read_line(&mut val)
            .expect("Failed to read line");

        let num: i128 = val.trim().parse().expect("Please enter a valid integer");
        self.set_value(num);

        d.t_scan();
    }
}

impl Scan for TU8 {
    fn t_scan(&mut self) {
        let mut d = Triadic::default();
        println!("Value: ");

        let mut val = String::new();
        io::stdin()
            .read_line(&mut val)
            .expect("Failed to read line");

        let num: u8 = val.trim().parse().expect("Please enter a valid integer");
        self.set_value(num);

        d.t_scan();
    }
}

impl Scan for TU16 {
    fn t_scan(&mut self) {
        let mut d = Triadic::default();
        println!("Value: ");

        let mut val = String::new();
        io::stdin()
            .read_line(&mut val)
            .expect("Failed to read line");

        let num: u16 = val.trim().parse().expect("Please enter a valid integer");
        self.set_value(num);

        d.t_scan();
    }
}

impl Scan for TU32 {
    fn t_scan(&mut self) {
        let mut d = Triadic::default();
        println!("Value: ");

        let mut val = String::new();
        io::stdin()
            .read_line(&mut val)
            .expect("Failed to read line");

        let num: u32 = val.trim().parse().expect("Please enter a valid integer");
        self.set_value(num);

        d.t_scan();
    }
}

impl Scan for TU64 {
    fn t_scan(&mut self) {
        let mut d = Triadic::default();
        println!("Value: ");

        let mut val = String::new();
        io::stdin()
            .read_line(&mut val)
            .expect("Failed to read line");

        let num: u64 = val.trim().parse().expect("Please enter a valid integer");
        self.set_value(num);

        d.t_scan();
    }
}

impl Scan for TU128 {
    fn t_scan(&mut self) {
        let mut d = Triadic::default();
        println!("Value: ");

        let mut val = String::new();
        io::stdin()
            .read_line(&mut val)
            .expect("Failed to read line");

        let num: u128 = val.trim().parse().expect("Please enter a valid integer");
        self.set_value(num);

        d.t_scan();
    }
}

impl Scan for TF32 {
    fn t_scan(&mut self) {
        let mut d = Triadic::default();
        println!("Value: ");

        let mut val = String::new();
        io::stdin()
            .read_line(&mut val)
            .expect("Failed to read line");

        let num: f32 = val.trim().parse().expect("Please enter a valid float");
        self.set_value(num);

        d.t_scan();
    }
}

impl Scan for TF64 {
    fn t_scan(&mut self) {
        let mut d = Triadic::default();
        println!("Value: ");

        let mut val = String::new();
        io::stdin()
            .read_line(&mut val)
            .expect("Failed to read line");

        let num: f64 = val.trim().parse().expect("Please enter a valid float");
        self.set_value(num);

        d.t_scan();
    }
}

impl Scan for TChar {
    fn t_scan(&mut self) {
        let mut d = Triadic::default();
        println!("Value: ");

        let mut val = String::new();
        io::stdin()
            .read_line(&mut val)
            .expect("Failed to read line");

        let c: char = val.trim().parse().expect("Please enter a valid character");
        self.set_value(c);

        d.t_scan();
    }
}

impl Scan for TBool {
    fn t_scan(&mut self) {
        let mut d = Triadic::default();
        println!("Value: ");

        let mut val = String::new();
        io::stdin()
            .read_line(&mut val)
            .expect("Failed to read line");

        let c: bool = val.trim().parse().expect("Please enter a valid character");
        self.set_value(c);

        d.t_scan();
    }
}

impl Scan for TString {
    fn t_scan(&mut self) {
        let mut d = Triadic::default();
        println!("Value: ");

        let mut val = String::new();
        io::stdin()
            .read_line(&mut val)
            .expect("Failed to read line");

        self.set_value(val);

        d.t_scan();
    }
}
