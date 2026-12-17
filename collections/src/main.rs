#[derive(Debug)]

enum SpreadSheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}

fn main() {
    // let mut vector = Vec::new();

    // vector.push(1);
    // vector.push(2);
    // vector.push(30);
    // vector.push(4);
    // vector.push(5);

    // let vector = vec![1,2,3];
    // println!("Vector is {vector:?} {:?}", vector);

    // // vector.push(5);

    // for i in vector {
    //     println!("{i}");
    // }

    // let mut i = 0;
    // while i < 5 {
    //     let mut j = 0;
    //     while j <= i {
    //         print!(" ");
    //         j += 1;
    //     }

    //     while j <= 10-i { 
    //         print!("*");
    //         j += 1;
    //     }

    //     println!();
    //     i += 1;
    // }


    // let mut v = vec![1, 2, 3, 4, 5];

    // for i in &mut v {
    //     *i *= 2;                   //We use * Dereference to modify the value
    // }
    // println!("Vector is {v:?}");

    let cells = vec![SpreadSheetCell::Int(20), SpreadSheetCell::Text(String::from("nice")), SpreadSheetCell::Float(2.0)];

    println!("My vec looks = {:?}", cells);

    for i in &cells {
        println!("{i:?}");
    }

    match cells.get(1) {
        Some(SpreadSheetCell::Int(value)) => println!("The value is int {value}"),
        Some(value) => println!("This is some other value {:?}", value),
        None => println!("None"),
    }

}
