fn main() {
	let mut height;
	
	// 繰り返し	ちなみにこれは、while(true)と同義
	loop {
		println!("身長(cm)は？");
		height = input_f(0.0); // 数値を標準入力から受け取る
		if height > 0.0 {
			break;
		}
		println!("正しい数値を入力してください");
	}
	
	// 標準体重を計算して表示
	let weight = 22.0 * (height / 100.0).powf(2.0);
	println!("標準体重は{:.1}kgです。", weight);
}

// 標準入力から文字列を得る
fn input_str() -> String {
	let mut s = String::new();
	std::io::stdin()
		.read_line(&mut s)
		.expect("入力エラー");
	s.trim_end().to_string()	// ';' 無しの最後の行はreturn文となるのがRustの仕様
}

// 標準入力から実数を入力(失敗したらdefault_valueを返す)
fn input_f(default_value: f64) -> f64 {
	let s = input_str();
    //
    // trim().parse()は、文字列を数値に変換するメソッドで, Result型を返す
    // Result型は、成功した場合と失敗した場合の両方を表現するための型
    // Ok(v)は成功した場合、Err(_)は失敗した場合となる
    // ちなみに、expectはエラーが起こった時にメッセージを表示してプログラムを終了する
    // unwrapはエラーが起こった時にパニックを起こすという違いがあるが、
    // どちらもエラーが起こった時にプログラムを終了するという点でResult型の扱い方の一つである
    // プログラムを終了させていいのか、そうではないのかで使い分けるという感じかな
	match s.trim().parse() {
		Ok(v) => v,
		Err(_) => default_value,
	}
}
