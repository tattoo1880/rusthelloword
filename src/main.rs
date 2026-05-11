
// use std::collections::HashMap;


// #[derive(Debug)]
// struct User {
//     name: String,
//     active: bool,
//     age: u8,
//     email: String,
// }
//
// fn main() {
//     println!("Hello, world!");
//
//     // 赋值
//     let a = 1;
//     let b = 1u32;
//     println!("a: {}", a);
//     println!("a: {a}");
//     println!("b: {}", b);
//     println!("b: {b}");
//
//     //todo 创建一个可以赋值的变量
//     let mut c = 1;
//     println!("c: {}", c);
//     c = 2;
//     println!("c: {}", c);
//
//     let d: u64 = 10_000_000_0000;
//     println!("d: {}", d);
//
//     let e: f64 = 1.02;
//     println!("e: {}", e);
//
//     let new_str: &str = "🇺🇸";
//     println!("my char {}", new_str);
//
//     //todo 字符串
//     let my_str = String::from("Hello, Rust!");
//     println!("my_str: {}", my_str);
//
//     for c in my_str.chars() {
//         println!("{}", c);
//     }
//
//     println!("my_str length: {}", my_str.chars().nth(7).unwrap());
//
//     if let Some(c) = my_str.chars().nth(7) {
//         println!("The 8th character is: {}", c);
//     } else {
//         println!("The string is too short.");
//     }
//
//     //todo 定长数组
//     let my_arry: [i32; 5] = [1, 2, 3, 4, 5];
//     println!("my_arry: {:?}", my_arry);
//
//     let months = [
//         "January",
//         "February",
//         "March",
//         "April",
//         "May",
//         "June",
//         "July",
//         "August",
//         "September",
//         "October",
//         "November",
//         "December",
//     ];
//     println!("months: {:?}", months);
//
//     let index_new = my_arry[0];
//     println!("index_new: {}", index_new);
//
//     //todo 动态数组
//
//     let mut v = Vec::new();
//     v.push(1);
//     println!("v: {:?}", v);
//
//     //todo hashmap
//
//     let mut myhash_map = HashMap::new();
//     myhash_map.insert(String::from("Hello"), 5);
//
//     myhash_map.insert(String::from("World"), 6);
//
//     println!("myhash_map: {:?}", myhash_map);
//
//     //todo tup 元组
//     let my_tup = ("Hello", 5, 3.14);
//     println!("my_tup: {:?}", my_tup);
//
//     //struct
//
//     let user1 = User {
//         name: String::from("Alice"),
//         active: true,
//         age: 30,
//         email: String::from("xxx@e.com"),
//     };
//
//
//     println!("user1: name={}, active={}, age={}, email={}", user1.name, user1.active, user1.age, user1.email);
//
//     println!("user1: {:?}", user1);
//
//
//
//     let x = 1;
//     let y = if x % 2 == 0 { "even" } else { "odd" };
//
//     println!("x: {}, y: {}", x, y);
//
//
//
// }

mod pln;
mod gpln;
use gpln::mypln;

fn main() {

    pln::plninfirst();
    mypln::myplnuseraz();




}