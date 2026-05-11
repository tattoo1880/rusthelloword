fn main() {
    println!("Hello, world!");


    // 赋值
    let a = 1;
    let b = 1u32;
    println!("a: {}", a);
    println!("a: {a}");
    println!("b: {}", b);
    println!("b: {b}");


    //todo 创建一个可以赋值的变量
    let mut c = 1;
    println!("c: {}", c);
    c = 2;
    println!("c: {}", c);



    let d: u64 = 10_000_000_0000;
    println!("d: {}", d);

    let e: f64 = 1.02;
    println!("e: {}", e);

    let new_str: &str = "🇺🇸";
    println!("my char {}",new_str);


    //todo 字符串
    let my_str = String::from("Hello, Rust!");
    println!("my_str: {}", my_str);

    for c in my_str.chars() {
        println!("{}", c);
    }

    println!("my_str length: {}", my_str.chars().nth(7).unwrap());

    if let Some(c) = my_str.chars().nth(7) {
        println!("The 8th character is: {}", c);
    } else {
        println!("The string is too short.");
    }


    //todo 定长数组
    let my_arry: [i32; 5] = [1, 2, 3, 4, 5];
    println!("my_arry: {:?}", my_arry);

    let months = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    println!("months: {:?}", months);

    let index_new = my_arry[0];
    println!("index_new: {}", index_new);


    //todo 动态数组

    let mut v = Vec::new();
    v.push(1);
    println!("v: {:?}", v);


}