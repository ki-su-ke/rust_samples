// Rustでさいころを振るプログラム
// ここではrandクレートのRngを使用している(Cargo.tomlの[dependancy]を参照)こと、
// for文などでの範囲指定の書き方に注意しておこう
// 例：
// 0..5　->　C++などでは、i < 5
// 1 ..=6 -> C++などでは、i <= 6

use rand::Rng;

fn main() {
	// 乱数の生成器を用意
	let mut rng = rand::thread_rng();
	//
	// 5回さいころを振る
	for _ in 0..5 {
		// 1から6の乱数を生成
		let dice = rng.gen_range(1..=6);
		println!("{}", dice);
	}
}