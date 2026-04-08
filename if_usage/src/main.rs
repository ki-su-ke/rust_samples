fn main() {
	let n = 5;
	
	// Rustには三項演算子がない
	// 代わりにif式を用いて同様の処理が可能
	// if式は値を返すため、変数に代入できる
	// 注意：値を返すif式では各分岐の末尾にセミコロンを付けない
    // ちなみにこの場合のエラーは、
    // help: consider removing this semicolon(このセミコロンを除去することを検討してください)
    // となる
	let hantei = if n % 2 == 0 { "偶数" } else { "奇数" };
	
	println!("{}", hantei);

    // if式は値を返すため、複数の条件分岐も可能
    let hantei2 = if n % 2 == 0 {
        "偶数"
    } else if n == 1 {
        "1です"
    } else if n == 3 {
        "3です"
    } else {
        "奇数"
    };
    println!("{}", hantei2);
}