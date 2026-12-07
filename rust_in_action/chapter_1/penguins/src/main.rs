fn main(){
    let penguin_data = "\
        common name,length (cm)
        Little penguin,33 
        ,

        Yellow-eyed penguin,65 
        Fiordland penguin,60 
        Invalid,data 
    ";
    let records = penguin_data.lines();

    for (i, record) in records.enumerate() {
        if i==0 || record.trim().is_empty(){
            println!("Skipping record {}", i);
            continue;
        }
        let fields: Vec<_> = record.split(',').map(|field| field.trim()).collect();

        if cfg!(debug_assertions) {
            eprintln!("debug: {:?} -> {:?}",record, fields); // Prints to stderr
        }

        let name = fields[0];
        if let Ok(length) = fields[1].parse::<f32>() { // Attempts to parse the length as a float 
            println!("{} , {}cm", name, length);
        }else {
            eprintln!("Error {}: {:?}", i,);
        }
    }

}

// Vec<_> is a vector type in Rust that can hold a variable number of elements of the same type. In this case, it is used to store the fields of each record after splitting the record string by commas. The `collect()` method is called to gather the results of the iterator into a vector.
// _ is a placeholder type that allows the compiler to infer the type of the elements in the vector based on the context. In this case, it will be inferred as `&str` since we are splitting a string and collecting the resulting substrings.
// Macros are used to simplify the comman patterns but how do they do it?