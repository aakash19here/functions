fn main() {
    //statement and experssions
    // statement -> do not return a value
    // expressions -> returns result

    //statement
    let _y = 6;

    // statement using an expression
    let y = {
        let x = 6;

        // below line should not end with semicolon as it'll make it a statement
        x + 1
    };

    println!("The value of y is {y}");

    let x = add_one(1);

    println!("Value of x is {x}")
}

// fn add(a: i32, b: i32) -> i32 {
//     return a + b;
// }

fn add_one(num: i32) -> i32 {
    num + 1
}
