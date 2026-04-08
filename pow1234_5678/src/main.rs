//
// BigIntを使って1234の5678乗を計算する
// また、それを題材にして、BigIntというかクレートの使い方を学ぶ
//
// Crateの基本的な使い方
// BigIntを使いたい時は以下の通り
// ・Cargo.tomlにnum-bigintを追加する
// ・src/main.rsでuse num_bigint::BigInt;とする
//

// BigIntを使うための宣言
use num_bigint::BigInt;

fn main() {
	// BigIntのオブジェクトを作って値を設定
	let v = BigInt::from(1234);
	
	// 5678乗を計算
	println!("{}", v.pow(5678));
}
