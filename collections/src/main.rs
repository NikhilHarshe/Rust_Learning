// #[derive(Debug)]

// enum SpreadSheetCell {
//     Int(i32),
//     Float(f64),
//     Text(String),
// }

// fn main() {
//     // let mut vector = Vec::new();

//     // vector.push(1);
//     // vector.push(2);
//     // vector.push(30);
//     // vector.push(4);
//     // vector.push(5);

//     // let vector = vec![1,2,3];
//     // println!("Vector is {vector:?} {:?}", vector);

//     // // vector.push(5);

//     // for i in vector {
//     //     println!("{i}");
//     // }

//     // let mut i = 0;
//     // while i < 5 {
//     //     let mut j = 0;
//     //     while j <= i {
//     //         print!(" ");
//     //         j += 1;
//     //     }

//     //     while j <= 10-i {
//     //         print!("*");
//     //         j += 1;
//     //     }

//     //     println!();
//     //     i += 1;
//     // }

//     // let mut v = vec![1, 2, 3, 4, 5];

//     // for i in &mut v {
//     //     *i *= 2;                   //We use * Dereference to modify the value
//     // }
//     // println!("Vector is {v:?}");

//     let cells = vec![SpreadSheetCell::Int(20), SpreadSheetCell::Text(String::from("nice")), SpreadSheetCell::Float(2.0)];

//     println!("My vec looks = {:?}", cells);

//     for i in &cells {
//         println!("{i:?}");
//     }

//     match cells.get(1) {
//         Some(SpreadSheetCell::Int(value)) => println!("The value is int {value}"),
//         Some(value) => println!("This is some other value {:?}", value),
//         None => println!("None"),
//     }

// }

use std::collections::HashMap;

fn main() {
    // let mut hello = String::from("Hellow");

    // hello.push_str(" world");
    // hello.push('.');

    // println!("{hello}");

    // let mut scores = HashMap::new();

    // scores.insert(String::from("Yellow"), 50);
    // scores.insert(String::from("Blue"), 10);

    // let score = scores.get(&String::from("Yellow")).copied().unwrap_or(0);

    // println!("Score = {score}");

    // println!("Scores is {}", scores["Yellow"]);

    // Overwites the value
    // scores.insert(String::from("Blue"), 5);

    // Insert if key not present
    // scores.entry(String::from("Blue")).or_insert(0);

    // for (key, value) in &scores {
    //     println!("{} => {}", key, value);
    // }

    let text = "hellow world wornderful world";

    word_count(text);
    
}

fn word_count(text: &str) {
    let mut map = HashMap::new();

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1; // * for derecerance (memory to actual value)
    }

    for (k, v) in map {
        println!("{k} -> {v}");
    }
}
