use rand::thread_rng;
use rand::seq::index::sample;
use triadic_rust::data_structures::t_table::Ttable;
use triadic_rust::data_types::triadic_type::Ttypes;

pub fn split(data:Ttable,testing_size:f32)->(Ttable,Ttable){
    let mut testing=Ttable::new();
    let mut training=Ttable::new();

    let size =data.get_size();
    let no_of_test_row = (size as f32 *testing_size) as usize;
    let indices=get_random_values(size,no_of_test_row);

    let mut index = 0 as usize;
    for i in 0..size{
        if i == indices[index]{
            testing.insert_row(&data.get_row(i as i32));
            if index< (no_of_test_row-1){
                index+=1;
            }
        }
        else{
            training.insert_row(&data.get_row(i as i32));

        }
    }
    let header_list = data.get_headers_list().get_value();
    training.insert_header_list(&header_list);
    testing.insert_header_list(&header_list);

    return (testing,training)
}


pub fn get_random_values(max:usize,sample_size:usize) ->Vec<usize> {

    let mut rng = thread_rng();
    let mut indices = sample(&mut rng, max, sample_size)
        .into_vec();

    indices.sort();

    indices
}
