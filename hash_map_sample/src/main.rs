use std::collections::HashMap;

fn main() {
    let text = "hello world wonderful world";
    
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        println!("{}", *count);
        *count += 1;
        /*
        map.entry(key_name)は、引数のキーに該当するvalueへの参照を返す。
        map.or_insert(initial_value)は、keyが存在しなければ
        keyをセットし、初期値としてinitial_valueをセットする。
        そうして返った参照値 count は、*countという形で参照外しを行い値を更新する。
        countは参照値なので、*count += 1 でmapのvalueが更新されるということになる。
        */
    }
    
    println!("{:?}", map);
    
    //キーへの参照を取得
    if let Some(value) = map.get("hello") {
        println!("The value for 'hello' is : {}", value);
    }
    
    // すべての key ; value を表示
    for (key, value) in &map {
        println!("key: {}, value: {}", key, value);
    }
}
// fn main() {
//     println!("Hello, world!");
// }
