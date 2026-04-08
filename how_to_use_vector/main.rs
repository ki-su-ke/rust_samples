fn main() {
    let mut v = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v.push(4);
    v.push(5);
    
    for i in &v {
        print!("{}\n", i);
    }
    //
    // for文の際に、&vとすると借用。借用なので、for文の後も使える。
    // &を使わず、for i in v{} とすると、ムーブが起こり所有権が移動する。
    // 所有権が移動してしまうと、「消費」してしまうことになるので
    // for文の後にアクセスするとエラーになる。
    
    print!("{:?}", v);
    
    for i in &mut v {
        *i += 50;
    }
    println!("{:?}", v);
    
    //　enumを利用することで、Vectorの中身を違う型で持つことができる
    #[derive(Debug)]
    enum SpreadSheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }
    let row = vec![
        SpreadSheetCell::Int(3),
        SpreadSheetCell::Text(String::from("blue")),
        SpreadSheetCell::Float(1.23),
    ];
    println!("enumを利用した複数型のコンテンツを持つVector：{:?}", row);
    // print!("{:?}", row);
    //
    //  そして、実際に使用しないとWarningが出るというのがRustの仕様なので、
    //  一応アクセスしておく
    for cell in &row {
        match cell {
            SpreadSheetCell::Int(value) => println!("Int={}", value),
            SpreadSheetCell::Float(value) => println!("Float={}", value),
            SpreadSheetCell::Text(value) => println!("Text={}", value),
        }
    }

}