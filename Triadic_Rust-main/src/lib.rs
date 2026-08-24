pub mod confusion_matrix;
pub mod evaluation_metrices;
pub mod prelude;
pub mod t_enum;
pub mod t_print;
pub mod t_scan;
pub mod tri;
pub mod type_cast;
pub mod data_types {
    pub mod t_bool;
    pub mod t_char;
    pub mod t_f32;
    pub mod t_f64;
    pub mod t_i128;
    pub mod t_i16;
    pub mod t_i32;
    pub mod t_i64;
    pub mod t_i8;
    pub mod t_string;
    pub mod t_u128;
    pub mod t_u16;
    pub mod t_u32;
    pub mod t_u64;
    pub mod t_u8;
    pub mod triadic;
    pub mod triadic_type;
}
pub mod operators {
    pub mod op_bool;
    pub mod op_f32;
    pub mod op_f64;
    pub mod op_i128;
    pub mod op_i16;
    pub mod op_i32;
    pub mod op_i64;
    pub mod op_i8;
    pub mod op_string;
    pub mod op_tchar;
    pub mod op_u128;
    pub mod op_u16;
    pub mod op_u32;
    pub mod op_u64;
    pub mod op_u8;
    pub mod triadic_op;
}
pub mod data_structures {
    pub mod t_array;
    pub mod t_row;
    pub mod t_table;
}
#[cfg(test)]
pub mod tests;

#[macro_export]
macro_rules! tri {
    ($value:expr) => {
        $crate::tri::Tri::new($value)
    };
    ($value:expr, T) => {
        $crate::tri::Tri::with_degree($value, $crate::t_enum::Degree::T)
    };
    ($value:expr, F) => {
        $crate::tri::Tri::with_degree($value, $crate::t_enum::Degree::F)
    };
    ($value:expr, L) => {
        $crate::tri::Tri::with_degree($value, $crate::t_enum::Degree::L)
    };
    ($value:expr, $degree:expr) => {
        $crate::tri::Tri::with_degree($value, $degree)
    };
}
