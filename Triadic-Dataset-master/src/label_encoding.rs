use triadic_rust::{data_structures::t_row::RDataType, data_types::{t_i32::TI32, triadic_type::Ttypes}};

pub fn label_encoding(data: Vec<RDataType>) -> Vec<RDataType>
{
    let mut encoded_data = Vec::<RDataType>::new();
    let mut labels = Vec::<String>::new();
    for c in data.iter(){
        match c {
          RDataType::String(c) =>{
              if labels.contains(&c.get_value())!= true{
                 labels.push(c.get_value());
              }
          },
          RDataType::Char(ch) => {
            let temp = ch.get_value().to_string();
            if labels.contains(&temp)!= true{
                labels.push(temp.clone());
             }
          },
          RDataType::Bool(b) =>{
            let temp = b.get_value().to_string();
            if labels.contains(&temp)!= true{
                labels.push(temp.clone());
             }
          }
          _=> println!("Value other than string."),
            }
     }

     for c in data.iter(){
        match c {
          RDataType::String(c) =>{
            let index=labels.iter().position(|x| *x == c.get_value());
            match index {
                Some(i) => {
                    let encoded_value = RDataType::Integer(TI32::new(i as i32,c.get_degree()));
                    encoded_data.push(encoded_value);
                },
                None => todo!(),
            }
          },
          RDataType::Char(ch) => {
            let temp = ch.get_value().to_string();
            let index=labels.iter().position(|x| *x == temp);
            match index {
                Some(i) => {
                    let encoded_value =RDataType::Integer(TI32::new(i as i32,ch.get_degree()));
                    encoded_data.push(encoded_value);
                },
                None => todo!(),
            }
          },
          RDataType::Bool(b) =>{
            let temp =b.get_value().to_string();
            let index=labels.iter().position(|x| *x == temp);
            match index {
                Some(i) => {
                    let encoded_value =RDataType::Integer(TI32::new(i as i32,b.get_degree()));
                    encoded_data.push(encoded_value);
                },
                None => todo!(),
            }
          }
          _=> println!("Value other than string."),
            }
     }

     return encoded_data;
}
