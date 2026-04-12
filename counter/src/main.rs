// Rust で人気投票の集計
use std::collections::HashMap;

// 投票データを定数として宣言
const V_DATA: &str = "C,C,A,A,A,B,C,C,B,B,B,C,B,C,B,A,C,C,B,C,C,C";

fn main() {
	// 集計用のHashMapを生成
	let mut c_map = HashMap::new();
	c_map.insert("A", 0);
	c_map.insert("B", 0);
	c_map.insert("C", 0);
	//
	// 投票データを集計
	for word in V_DATA.split(',') {
		c_map.insert(word, c_map[word]+1);
	}
	//
	// 集計して結果を表示
	for key in ["A", "B", "C"] {
		println!("{}: {:>2}", key, c_map[key]);
        // {:>2} は右揃えで2桁の幅で表示するという意味
	}
}