use std::{fmt, io};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Degree {
    T = 84,
    F = 70,
    L = 76,
}

impl Degree {
    pub fn is_true(self) -> bool {
        self == Degree::T
    }

    pub fn is_false(self) -> bool {
        self == Degree::F
    }

    pub fn is_limit(self) -> bool {
        self == Degree::L
    }

    pub fn as_char(self) -> char {
        get_char_from_enum(self)
    }

    pub fn tnot_1(self) -> Degree {
        match self {
            Degree::T => Degree::F,
            Degree::L => Degree::L,
            Degree::F => Degree::T,
        }
    }

    pub fn tnot_2(self) -> Degree {
        Degree::L
    }

    pub fn tnot_3(self) -> Degree {
        match self {
            Degree::T => Degree::L,
            Degree::L => Degree::F,
            Degree::F => Degree::T,
        }
    }

    pub fn tnot_4(self) -> Degree {
        match self {
            Degree::T => Degree::F,
            Degree::L => Degree::T,
            Degree::F => Degree::L,
        }
    }

    pub fn tand_1(self, other: Degree) -> Degree {
        prefer(self, other, [Degree::F, Degree::L, Degree::T])
    }

    pub fn tand_2(self, other: Degree) -> Degree {
        prefer(self, other, [Degree::L, Degree::F, Degree::T])
    }

    pub fn tand_3(self, other: Degree) -> Degree {
        prefer(self, other, [Degree::F, Degree::T, Degree::L])
    }

    pub fn tor_1(self, other: Degree) -> Degree {
        prefer(self, other, [Degree::T, Degree::L, Degree::F])
    }

    pub fn tor_2(self, other: Degree) -> Degree {
        prefer(self, other, [Degree::L, Degree::T, Degree::F])
    }

    pub fn tor_3(self, other: Degree) -> Degree {
        prefer(self, other, [Degree::T, Degree::F, Degree::L])
    }
}

impl Default for Degree {
    fn default() -> Self {
        Degree::L
    }
}

impl fmt::Display for Degree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_char())
    }
}

fn prefer(left: Degree, right: Degree, order: [Degree; 3]) -> Degree {
    let left_rank = order.iter().position(|degree| *degree == left).unwrap();
    let right_rank = order.iter().position(|degree| *degree == right).unwrap();
    if left_rank <= right_rank {
        left
    } else {
        right
    }
}

pub trait ConvertToDegree {
    fn enum_convert(&self) -> Degree;
}

impl ConvertToDegree for char {
    fn enum_convert(&self) -> Degree {
        match self.to_ascii_lowercase() {
            't' => return Degree::T,
            'f' => return Degree::F,
            'l' => return Degree::L,
            _ => return Degree::L,
        };
    }
}

impl ConvertToDegree for i32 {
    fn enum_convert(&self) -> Degree {
        match *self {
            84 => return Degree::T,
            70 | 80 => return Degree::F,
            76 => return Degree::L,
            _ => return Degree::L,
        };
    }
}

pub fn t_scan(temp_input_degree: &mut Degree) {
    println!("Degree:");
    let mut input_double_degree = String::new();
    io::stdin()
        .read_line(&mut input_double_degree)
        .expect("Failed to read line");
    let input_double_degree: char = input_double_degree.trim().chars().next().unwrap_or('\0');
    *temp_input_degree = input_double_degree.enum_convert();
}

pub fn t_print(d: Degree) {
    match d {
        Degree::T => println!("True"),
        Degree::F => println!("False"),
        Degree::L => println!("Limit"),
    }
}

pub fn get_char_from_enum(d: Degree) -> char {
    match d {
        Degree::T => 'T',
        Degree::F => 'F',
        Degree::L => 'L',
    }
}
