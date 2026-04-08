mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}

        fn seat_at_table() {}
    }

    pub mod serving {
        fn take_order() {}

        pub fn serve_order() {}

        fn take_payment() {}
    }
}

pub mod back_of_house {
    pub struct Breakfast {
        pub toast: String,
        seasonal_fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                seasonal_fruit: String::from("peaches"),
            }
        }
    }

    pub enum Appetizer {
        Soup,
        Salad,
    }

    pub fn fix_incorrect_order() {
        cook_order();
        // super::serve_order();
        super::front_of_house::serving::serve_order();
    }

    fn cook_order() {}

}

// 上で定義しているモジュールは絶対パスと相対パスの両方でアクセスすることができる
pub fn eat_at_restaurant() {
    // Absolute path
    crate::front_of_house::hosting::add_to_waitlist();

    // Relative path
    front_of_house::hosting::add_to_waitlist();

    //
    // Breakfast構造体の使用例
    //
    // Order a breakfast in the summer with Rye toast
    // 夏にライ麦パン付きの朝食を注文
    let mut meal = back_of_house::Breakfast::summer("Rye");
    //
    // Change our mind about what bread we'd like
    // やっぱり別のパンにする
    meal.toast = String::from("Wheat");
    println!("I'd like {} toast please", meal.toast);
    //
    // The next line won't compile if we uncomment it: we're not allowed
    // to see or modify the seasonal fruit that comes with the meal.
    // 下の行のコメントを外すとコンパイルできない。
    // 食事についてくる季節のフルーツを知ることも修正することも許されていないので。
    // meal.seasonal_fruit = String::from("blueberries");

    //
    // Appetizer列挙型の使用例
    let order1 = back_of_house::Appetizer::Soup;
    let order2 = back_of_house::Appetizer::Salad;
    println!("order1 and order2 prepared! {} {}", order1 as u8, order2 as u8);
}
/*
*/