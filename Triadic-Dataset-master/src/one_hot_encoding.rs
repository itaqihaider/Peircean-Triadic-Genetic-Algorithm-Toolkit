use std::collections::HashMap;

use triadic_rust::{data_structures::{t_row::RDataType, t_table::Ttable}, data_types::{t_i32::TI32, t_string::TString, triadic_type::Ttypes}};

pub fn one_hot_encoding(
    data: Vec<RDataType>,
    col_name:TString
) ->  (HashMap<String, Vec<RDataType>>,Vec<TString>) {
    let mut labels = Vec::<String>::new();
    for c in data.iter() {
        match c {
            RDataType::String(c) => {
                if labels.contains(&c.get_value()) != true {
                    labels.push(c.get_value());
                }
            }
            RDataType::Char(ch) => {
                let temp = ch.get_value().to_string();
                if labels.contains(&temp) != true {
                    labels.push(temp.clone());
                }
            }
            RDataType::Bool(b) => {
                let temp = b.get_value().to_string();
                if labels.contains(&temp) != true {
                    labels.push(temp.clone());
                }
            }
            _ => println!("Value other than string."),
        }
    }
     let mut new_labels=Vec::<TString>::new();
    for l in labels.iter(){
        new_labels.push(TString::new(l.clone(),col_name.get_degree()));
    }
    let mut encoded_data = HashMap::<String, Vec<RDataType>>::new();

    for d in data.iter() {
        match d {
            RDataType::String(tstring) => {
                for l in labels.iter() {
                    let mut value = 0;
                    if l.eq(&tstring.get_value())==true {
                        value += 1;
                    }

                    match encoded_data.get_mut(l) {
                        Some(v) => {
                            let temp = RDataType::Integer(TI32::new(value, tstring.get_degree()));
                            v.push(temp);
                        }
                        None => {
                            let mut v = Vec::<RDataType>::new();
                            let temp = RDataType::Integer(TI32::new(value, tstring.get_degree()));
                            v.push(temp);
                     encoded_data.insert(l.clone(), v);
                        }
                    }
                }
            }
            RDataType::Char(tchar) => {
                let tstring = TString::new(tchar.get_value().to_string(), tchar.get_degree());
                for l in labels.iter() {
                    let mut value = 0;
                    if l.eq(&tstring.get_value()) {
                        value += 1;
                    }

                    match encoded_data.get_mut(l) {
                        Some(v) => {
                            let temp = RDataType::Integer(TI32::new(value, tstring.get_degree()));
                            v.push(temp);
                        }
                        None => {
                            let mut v = Vec::<RDataType>::new();
                            let temp = RDataType::Integer(TI32::new(value, tstring.get_degree()));
                            v.push(temp);
                     encoded_data.insert(l.clone(), v);
                        }
                    }
                }
            }
            RDataType::Bool(tbool) => {
                let tstring = TString::new(tbool.get_value().to_string(), tbool.get_degree());
                for l in labels.iter() {
                    let mut value = 0;
                    if l.eq(&tstring.get_value()) {
                        value += 1;
                    }

                    match encoded_data.get_mut(l) {
                        Some(v) => {
                            let temp = RDataType::Integer(TI32::new(value, tstring.get_degree()));
                            v.push(temp);
                        }
                        None => {
                            let mut v = Vec::<RDataType>::new();
                            let temp = RDataType::Integer(TI32::new(value, tstring.get_degree()));
                            v.push(temp);
                        encoded_data.insert(l.clone(), v);
                        }
                    }
                }
            }
            _ => {
                println!("Label_encoder:Value is either float or integer");
            }
        }
    }
    return (encoded_data,new_labels);
}

pub fn concatenate_data(mut data:Ttable , encoded_data:HashMap<String,Vec<RDataType>>,col_name:TString) -> Ttable
{
    for i in 0..data.get_size(){
        for (key,value) in encoded_data.clone(){
            let name = TString::new(key, col_name.get_degree());
            if i==0{
                data.insert_header(&name);
            }
            data.insert_val(value[i].clone(), i as i32, name);
        }
    }
    data
}
