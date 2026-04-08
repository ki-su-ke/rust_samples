
mod front_of_house;
pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
    hosting::add_to_waitlist();
    hosting::add_to_waitlist();
}

/*
参照：https://doc.rust-jp.rs/book-ja/ch07-05-separating-modules-into-different-files.html
*/