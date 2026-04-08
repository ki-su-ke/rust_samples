// Rust でBMI肥満度判定
fn main() {
	// 身長と体重入力
	let height_cm = input("身長(cm)は？");
	let weight = input("体重(kg)は？");
	
	// BMIの計算
	let height = height_cm / 100.0;
	let bmi = weight / height.powf(2.0);
	
	println!("BMI = {:.1}", bmi);
	
	// 肥満度判定
	if bmi < 18.5 { println!("低体重"); }
	else if bmi < 25.0 { println!("普通体重"); }
	else if bmi < 30.0 { println!("肥満1度"); }
	else if bmi < 35.0 { println!("肥満2度"); }
	else if bmi < 40.0 { println!("肥満3度"); }
	else { println!("肥満4度"); }
}

fn input(prompt: &str) -> f64 {
	// メッセージを表示
	println!("{}", prompt);
	
	// 入力を得る
	let mut s = String::new();
	std::io::stdin().read_line(&mut s).expect("入力でエラーが起こりました");
	
	// 空白を除去して数値に変換
	return s.trim().parse().expect("数値変換エラー");
    //
    // なお、上の数値→文字列変換は、.trim()で空白を除去してから
    // .parse()で数値に変換しているが、ここでは自動推論によりf64型としている
    // 推論を使わないのであれば、明示的に型を指定する必要がある
    // ex) s.trim().parse::<f64>().expect("数値変換エラー");
    // 
    // Rustの数値→文字列変換は、.to_string()やformat!()などで行うこともできる

}