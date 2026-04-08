//
// Rustでシーザー暗号のエンコード/デコードを行う関数
//	シーザー暗号とは文字の置き換え
//	引数のshiftで指定された値分後ろとなるアルファベットに置き換える
//
fn encrypt(text: &str, shift: i16) -> String {
    // 'A'と'Z'の文字コードをi16で得る
    let code_a = 'A' as i16;
    let code_z = 'Z' as i16;
    let code_a_small = 'a' as i16;
    let code_z_small = 'z' as i16;

    // 結果を代入する変数を用意(mutableな変数を用意)
    let mut result = String::new();

    for ch in text.chars() {
        // 文字コードに変換
        let mut code = ch as i16;

        // AからZの間なら、shift分ずらす
        if code_a <= code && code <= code_z {
            code = (code - code_a + shift + 26) % 26 + code_a;
        } else if code_a_small <= code && code <= code_z_small {
            // aからzの間なら、shift分ずらす
            code = (code - code_a_small + shift + 26) % 26 + code_a_small;
        }
        //
		// 文字コードから文字に変換
        result.push((code as u8) as char);
    }
    // return result; // Rustでは、最後の式が関数の返り値となるため、return文は省略できる
    result
}

//
// Rustではクロージャー(他の言語でいうラムダ式)も利用できる
// クロージャ―の書式は以下の通り
//    let クロージャ―名 = |引数| { 処理 }
//    多分だけど、JavaScriptみたいに一行なら{}はいらないっぽい
//    let クロージャ―名 = |引数| 処理
//
// というわけで、上記のencrypt関数をもっと短くRustっぽく書いた版
fn elegant_encrypt(text: &str, shift: i16) -> String {
    let a = 'A' as i16;
    let is_az = |c| 'A' <= c && c <= 'Z';
    let a_small = 'a' as i16;
    let is_az_small = |c| 'a' <= c && c <= 'z';
    let conv = |c| (((c - a + shift + 26) % 26 + a) as u8) as char;
    let conv_small = |c| (((c - a_small + shift + 26) % 26 + a_small) as u8) as char;
    let enc1 = |c| {
        if is_az(c) {
            // 大文字の場合はここでコンバート
            conv(c as i16)
        } else if is_az_small(c) {
            // 小文字の場合はここでコンバート
            conv_small(c as i16)
        } else {
            // それ以外の文字はそのまま
            c
        }
    };
    //
    // 文字を一文字ずつ分解して(text.chars())、クロージャ―enc1で変換して、
    // 最後にcollect()でStringとしてまとめる
    return text.chars().map(|c| enc1(c)).collect();
}

fn main() {
    let enc = encrypt("This is sample ceaser crypt.", 3);
    let dec = encrypt(&enc, -3);	//	3文字ずらしてエンコードしたので、3文字元に戻すことでデクリプトとなる
    println!("{} => {}", enc, dec);
    //
    // elegant_encrypt関数も呼び出してみる
    let enc2 = elegant_encrypt("This is sample ceaser crypt.", 3);
    let dec2 = elegant_encrypt(&enc2, -3);
    println!("{} => {}", enc2, dec2);
}
