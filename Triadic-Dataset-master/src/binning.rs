use triadic_rust::{data_structures::{t_row::RDataType, t_table::Ttable},data_types::{t_string::TString, triadic::Triadic, triadic_type::Ttypes}};
pub fn add_bins(mut data: Ttable, class_name: TString,bin_count: i32) -> (Ttable, TString ,Vec<f32>) {
    let mut range = Vec::<f32>::new();
    let bin_size= data.get_size() as f32 / bin_count as f32;
    println!("Bin size: {}", bin_size);
    let name = class_name.get_value() + "_bin";
    let col_name = TString::new(name, class_name.get_degree());
    data.insert_header(&col_name);
    let mut index = 0;
    while index < data.get_size() {
        let previous_index = index;
        index += bin_size as usize;
        println!("Index: {}", index);
        if index < data.get_size() {
            let val = data.get_value(index as i32, class_name.clone());
            match val {
                RDataType::Float(tf32) => {
                    range.push(tf32.get_value());
                    let bin_name = "Bin".to_string() + &range.len().to_string();
                    for i in previous_index..index {
                        let pre_val = data.get_value(i as i32, class_name.clone());
                        let val = RDataType::String(TString::new(bin_name.clone(), get_degree(pre_val)));
                        data.insert_val(val.clone(), i as i32, col_name.clone());
                    }
                },
                RDataType:: Integer(ti32) => {
                    range.push(ti32.get_value() as f32);
                    let bin_name = "Bin".to_string() + &range.len().to_string();
                    for i in previous_index..index {
                        let pre_val = data.get_value(i as i32, class_name.clone());
                        let val = RDataType::String(TString::new(bin_name.clone(), get_degree(pre_val)));
                        data.insert_val(val.clone(), i as i32, col_name.clone());
                    }
                },
                _ => todo!(),
            }
    }
    else if index == data.get_size() {
        let val = data.get_value(index as i32 - 1, class_name.clone());
        match val {
            RDataType::Float(tf32) => {
                range.push(tf32.get_value());
                let bin_name = "Bin".to_string() + &range.len().to_string();
                for i in previous_index..index {
                    let pre_val = data.get_value(i as i32, class_name.clone());
                    let val = RDataType::String(TString::new(bin_name.clone(), get_degree(pre_val)));
                    data.insert_val(val.clone(), i as i32, col_name.clone());
                }
            },
            RDataType::Integer(ti32) => {
                range.push(ti32.get_value() as f32);
                let bin_name = "Bin".to_string() + &range.len().to_string();
                for i in previous_index..index {
                    let pre_val = data.get_value(i as i32, class_name.clone());
                    let val = RDataType::String(TString::new(bin_name.clone(), get_degree(pre_val)));
                    data.insert_val(val.clone(), i as i32, col_name.clone());
                }
            },
            _ => todo!(),
        }
    }
    else {
        let num = range.len();
        let bin_name = "Bin".to_string() + &num.to_string();
        for i in previous_index..data.get_size() {
            let pre_val = data.get_value(i as i32, class_name.clone());
            let val = RDataType::String(TString::new(bin_name.clone(), get_degree(pre_val)));
            data.insert_val(val.clone(), i as i32, col_name.clone());
        }
    }
}
(data, col_name,range)
}

pub fn get_degree(val: RDataType) -> Triadic {
    match val {
        RDataType::Float(tf32) => tf32.get_degree(),
        RDataType::Integer(ti32) => ti32.get_degree(),
        RDataType::String(tstr) => tstr.get_degree(),
        _ => todo!(),
    }
}
